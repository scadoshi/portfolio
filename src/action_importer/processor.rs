//! The import itself, in the app's own lines: known ids are skipped, a batch is filled and posted,
//! a batch with a missing ticket goes again ticket by ticket, and what Halo took joins the cache.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use super::action_object::{ActionId, ActionObject};
use super::client::{ActionClient, PostError, TICKET_NOT_FOUND};
use super::file::RowError;
use super::format;
use super::stand_ins::{Cache, Instant, error, info, warn};

/// An action that did not get into Halo, and why.
#[derive(Debug)]
pub(crate) struct FailedAction {
    /// The action as read from its file.
    pub(crate) action: ActionObject,
    /// The kind of failure, as retry.csv and summary.json show it.
    pub(crate) error_type: String,
}

/// What one file came to.
#[derive(Debug)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the demo shows each row; the tests read the counts"
    )
)]
pub(crate) struct ProcessingStats {
    /// Rows read, whatever became of them.
    pub(crate) processed: usize,
    /// Actions Halo took.
    pub(crate) imported: usize,
    /// Actions not posted: already in Halo, or for a missing ticket.
    pub(crate) skipped: usize,
    /// The skips that were for a ticket Halo answered 404 for; the rest were
    /// ids already in Halo. They go to retry.csv but do not count as failed.
    pub(crate) skipped_missing_ticket: Vec<FailedAction>,
    /// Actions Halo did not take.
    pub(crate) failed: Vec<FailedAction>,
    /// Rows that did not read as actions.
    pub(crate) unparsed: Vec<RowError>,
}

struct TicketGroupedResult {
    /// In ticket order, so the log lists them that way.
    missing_tickets: BTreeSet<u32>,
    imported_actions: Vec<ActionObject>,
    failed_actions: Vec<FailedAction>,
}

/// Posts a batch Halo answered 404 again, one ticket's actions at a time in
/// ticket order, to find which tickets are missing. A group that fails fails
/// all of its ticket's actions.
async fn retry_by_ticket_groups(
    client: &ActionClient,
    batch: Vec<ActionObject>,
) -> TicketGroupedResult {
    let mut result = TicketGroupedResult {
        missing_tickets: BTreeSet::new(),
        imported_actions: Vec::new(),
        failed_actions: Vec::new(),
    };

    let batch_len = batch.len();
    let mut ticket_groups: BTreeMap<u32, Vec<ActionObject>> = BTreeMap::new();
    for action in batch {
        ticket_groups
            .entry(action.ticket_id)
            .or_default()
            .push(action);
    }

    info!(
        "Batch failed with 'not found' error - retrying {} ticket groups",
        ticket_groups.len()
    );

    for (ticket_id, actions) in ticket_groups {
        match client.post_action_objects(&actions).await {
            Ok(()) => {
                result.imported_actions.extend(actions);
            }
            Err(PostError::TicketNotFound { .. }) => {
                result.missing_tickets.insert(ticket_id);
                warn!(
                    "Ticket ID: {} not found - marking {} action(s) as failed",
                    ticket_id,
                    actions.len()
                );
                for action in actions {
                    result.failed_actions.push(FailedAction {
                        action,
                        error_type: TICKET_NOT_FOUND.to_string(),
                    });
                }
            }
            Err(e) => {
                error!(
                    "Failed to import {} action(s) for ticket {}: {}",
                    actions.len(),
                    ticket_id,
                    e
                );
                for action in actions {
                    result.failed_actions.push(FailedAction {
                        action,
                        error_type: e.error_type().to_string(),
                    });
                }
            }
        }
    }

    info!(
        "Ticket group retry complete: recovered {}/{} actions, identified {} missing ticket(s)",
        result.imported_actions.len(),
        batch_len,
        result.missing_tickets.len()
    );

    result
}

/// What a batch Halo did not take comes to.
struct FailedBatch {
    /// Actions a ticket by ticket retry got in after all.
    imported: Vec<ActionObject>,
    failed: Vec<FailedAction>,
    /// Whether the batch was posted again ticket by ticket.
    regrouped: bool,
}

/// Settles a batch whose post failed with `error`. A 404 marks its tickets
/// missing; a 404 on a batch of more than one action posts it again ticket by
/// ticket first, so one missing ticket fails only its own actions. Every other
/// error fails the whole batch. `label` names the batch in the log.
async fn settle_failed_batch(
    client: &ActionClient,
    batch: Vec<ActionObject>,
    error: PostError,
    missing_tickets: &mut HashSet<u32>,
    label: &str,
) -> FailedBatch {
    let not_found = matches!(error, PostError::TicketNotFound { .. });
    let batch_len = batch.len();

    if not_found && batch_len > 1 {
        warn!(
            "{} of {} actions failed with 'not found' error - retrying by ticket groups",
            label, batch_len
        );

        let search_result = retry_by_ticket_groups(client, batch).await;

        for ticket_id in &search_result.missing_tickets {
            missing_tickets.insert(*ticket_id);
            warn!(
                "Ticket ID: {} not found - will skip future actions for this ticket",
                ticket_id
            );
        }

        for failed_action in &search_result.failed_actions {
            error!(
                "Failed to import action ID: {} (ticket ID: {})",
                failed_action.action.action_id(),
                failed_action.action.ticket_id
            );
        }

        info!(
            "Ticket group retry complete: recovered {}/{} actions, identified {} missing ticket(s)",
            search_result.imported_actions.len(),
            batch_len,
            search_result.missing_tickets.len()
        );

        return FailedBatch {
            imported: search_result.imported_actions,
            failed: search_result.failed_actions,
            regrouped: true,
        };
    }

    // Not a 404, or a batch of one.
    let mut failed = Vec::new();
    for action in batch {
        if not_found {
            missing_tickets.insert(action.ticket_id);
            warn!(
                "Ticket ID: {} not found - will skip future actions for this ticket",
                action.ticket_id
            );
        }
        error!(
            "Failed to import action ID: {} (ticket ID: {}): {}",
            action.action_id(),
            action.ticket_id,
            error
        );
        failed.push(FailedAction {
            action,
            error_type: error.error_type().to_string(),
        });
    }
    FailedBatch {
        imported: Vec::new(),
        failed,
        regrouped: false,
    }
}

/// Records `actions` as imported: their ids count as existing for the rest of
/// the run and are appended to the cache straight away.
fn record_imported(cache: &Cache, existing_ids: &mut HashSet<ActionId>, actions: &[ActionObject]) {
    existing_ids.extend(actions.iter().map(ActionObject::action_id));
    let ids: Vec<String> = actions.iter().map(|a| a.action_id().to_string()).collect();
    if let Err(e) = cache.record_imported(&ids) {
        warn!("Failed to update cache with imported IDs: {}", e);
    }
}

/// Settings for a run, the same for every file.
#[derive(Debug)]
pub(crate) struct ProcessConfig<'a> {
    /// Posts the actions. `None` in parse-only mode.
    pub(crate) action_client: Option<&'a ActionClient>,
    /// Where each posted id is recorded as it succeeds.
    pub(crate) cache: &'a Cache,
    /// Read and count the rows without posting them.
    pub(crate) only_parse: bool,
    /// How many actions go in one post.
    pub(crate) batch_size: usize,
}

/// One run over a list of files. It carries what each file leaves for the
/// next: the ids already in Halo, which grow as posts succeed, and how long
/// each file took.
#[derive(Debug)]
pub(crate) struct Run<'a> {
    config: ProcessConfig<'a>,
    /// Ids already in Halo, from the cache plus every id this run has posted.
    existing_ids: HashSet<ActionId>,
    /// Tickets Halo answered 404 for; their later actions, in any file, are
    /// skipped.
    missing_tickets: HashSet<u32>,
    sheet_times: Vec<f64>,
    total_sheets: usize,
}

/// One file's progress while its rows are read and posted.
struct Sheet {
    total_rows: usize,
    processed: usize,
    imported: usize,
    skipped: usize,
    skipped_missing_ticket: Vec<FailedAction>,
    failed: Vec<FailedAction>,
    unparsed: Vec<RowError>,
    /// Seconds per action of each post, for the ETA.
    row_times: Vec<f64>,
    /// Skips not yet logged.
    pending_skips: usize,
    batch: Vec<ActionObject>,
    batch_start: Instant,
    batch_number: usize,
}

impl Sheet {
    /// Counts an action that is not posted.
    fn count_skip(&mut self) {
        self.skipped = self.skipped.saturating_add(1);
        self.pending_skips = self.pending_skips.saturating_add(1);
    }

    /// Logs the skips counted since the last time, if any.
    fn log_pending_skips(&mut self) {
        if self.pending_skips > 0 {
            info!(
                "Skipped {} entries (already exist)",
                format::format_number(self.pending_skips)
            );
            self.pending_skips = 0;
        }
    }
}

impl<'a> Run<'a> {
    /// A run of `total_sheets` files that starts out knowing `existing_ids`.
    pub(crate) fn new(
        config: ProcessConfig<'a>,
        existing_ids: HashSet<ActionId>,
        total_sheets: usize,
    ) -> Self {
        Self {
            config,
            existing_ids,
            missing_tickets: HashSet::new(),
            sheet_times: Vec::new(),
            total_sheets,
        }
    }

    /// Posts `rows` in batches, skipping ids already in Halo and actions of
    /// tickets found missing. `source` names the file in the log.
    pub(crate) async fn process_actions(
        &mut self,
        source: &str,
        rows: impl Iterator<Item = Result<ActionObject, RowError>>,
        total_rows: usize,
        sheet_number: usize,
    ) -> ProcessingStats {
        let mut sheet = Sheet {
            total_rows,
            processed: 0,
            imported: 0,
            skipped: 0,
            skipped_missing_ticket: Vec::new(),
            failed: Vec::new(),
            unparsed: Vec::new(),
            row_times: Vec::new(),
            pending_skips: 0,
            batch: Vec::new(),
            batch_start: Instant::now(),
            batch_number: 0,
        };
        let sheet_start = Instant::now();
        info!(
            "Processing sheet {} of {}: {} ({} rows)",
            sheet_number,
            self.total_sheets,
            source,
            format::format_number(total_rows)
        );
        for row in rows {
            let action = match row {
                Ok(action) => action,
                Err(e) => {
                    sheet.log_pending_skips();
                    error!("Failed to deserialize row in {}: {}", source, e);
                    sheet.processed = sheet.processed.saturating_add(1);
                    sheet.unparsed.push(e);
                    continue;
                }
            };
            sheet.processed = sheet.processed.saturating_add(1);
            let action_id = action.action_id();
            if self.config.only_parse {
                // Counted as a real run would: a repeated id is skipped.
                if self.existing_ids.insert(action_id) {
                    sheet.imported = sheet.imported.saturating_add(1);
                } else {
                    sheet.skipped = sheet.skipped.saturating_add(1);
                }
            } else if self.existing_ids.contains(&action_id)
                || sheet
                    .batch
                    .iter()
                    .any(|queued| queued.action_id() == action_id)
            {
                sheet.count_skip();
            } else if self.missing_tickets.contains(&action.ticket_id) {
                sheet.count_skip();
                sheet.skipped_missing_ticket.push(FailedAction {
                    action,
                    error_type: TICKET_NOT_FOUND.to_string(),
                });
            } else {
                sheet.batch.push(action);
                if sheet.batch.len() >= self.config.batch_size {
                    let remaining_rows = total_rows.saturating_sub(sheet.processed);
                    self.post_batch(&mut sheet, "Batch", remaining_rows).await;
                }
            }
        }
        if !sheet.batch.is_empty() {
            self.post_batch(&mut sheet, "Final batch", 0).await;
        }
        sheet.log_pending_skips();
        let sheet_duration = sheet_start.elapsed().as_secs_f64();
        self.sheet_times.push(sheet_duration);
        let avg_sheet_time = format::mean(&self.sheet_times);
        info!(
            "Completed sheet {} of {}: {} | {} processed, {} imported, {} skipped in {:.1}s | avg sheet time: {:.1}s",
            sheet_number,
            self.total_sheets,
            source,
            format::format_number(sheet.processed),
            format::format_number(sheet.imported),
            format::format_number(sheet.skipped),
            sheet_duration,
            avg_sheet_time
        );
        ProcessingStats {
            processed: sheet.processed,
            imported: sheet.imported,
            skipped: sheet.skipped,
            skipped_missing_ticket: sheet.skipped_missing_ticket,
            failed: sheet.failed,
            unparsed: sheet.unparsed,
        }
    }

    /// Posts the sheet's queued batch and empties it. `label` names the batch
    /// if it fails; `remaining_rows` feeds the ETA.
    async fn post_batch(&mut self, sheet: &mut Sheet, label: &str, remaining_rows: usize) {
        sheet.log_pending_skips();
        let batch = std::mem::take(&mut sheet.batch);
        let Some(client) = self.config.action_client else {
            for action in batch {
                error!(
                    "Action client not available for action ID: {} (ticket ID: {})",
                    action.action_id(),
                    action.ticket_id
                );
                sheet.failed.push(FailedAction {
                    action,
                    error_type: "Client unavailable".to_string(),
                });
            }
            sheet.batch_start = Instant::now();
            return;
        };
        match client.post_action_objects(&batch).await {
            Ok(()) => {
                let batch_count = batch.len();
                sheet.imported = sheet.imported.saturating_add(batch_count);
                sheet.batch_number = sheet.batch_number.saturating_add(1);

                let batch_time = sheet.batch_start.elapsed().as_secs_f64();
                sheet
                    .row_times
                    .push(batch_time / format::count_to_f64(batch_count));
                let avg_row_time = format::mean(&sheet.row_times);

                if let [action] = batch.as_slice()
                    && self.config.batch_size == 1
                {
                    info!(
                        "Imported action {}/{} (ID: {}, ticket: {}) | {} total skipped | {:.2}s/row | ETA: {}",
                        sheet.imported,
                        sheet.total_rows,
                        action.action_id(),
                        action.ticket_id,
                        format::format_number(sheet.skipped),
                        avg_row_time,
                        format::format_eta(remaining_rows, avg_row_time)
                    );
                } else {
                    let mut ticket_ids: Vec<u32> = batch.iter().map(|a| a.ticket_id).collect();
                    ticket_ids.sort_unstable();
                    ticket_ids.dedup();
                    let ticket_ids = ticket_ids
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let total_batches = sheet.total_rows.div_ceil(self.config.batch_size.max(1));
                    info!(
                        "Imported batch {}/{} | {}/{} actions (tickets: {}) | {} total skipped | {:.2}s/batch, {:.2}s/action | ETA: {}",
                        sheet.batch_number,
                        total_batches,
                        sheet.imported,
                        sheet.total_rows,
                        ticket_ids,
                        format::format_number(sheet.skipped),
                        batch_time,
                        avg_row_time,
                        format::format_eta(remaining_rows, avg_row_time)
                    );
                }

                record_imported(self.config.cache, &mut self.existing_ids, &batch);
            }
            Err(e) => {
                let batch_len = batch.len();
                let outcome =
                    settle_failed_batch(client, batch, e, &mut self.missing_tickets, label).await;
                if outcome.regrouped {
                    sheet.batch_number = sheet.batch_number.saturating_add(1);
                }
                let recovered = outcome.imported.len();
                sheet.imported = sheet.imported.saturating_add(recovered);
                if recovered > 0 {
                    record_imported(self.config.cache, &mut self.existing_ids, &outcome.imported);
                    let avg_action_time =
                        sheet.batch_start.elapsed().as_secs_f64() / format::count_to_f64(batch_len);
                    sheet
                        .row_times
                        .extend(std::iter::repeat_n(avg_action_time, recovered));
                }
                sheet.failed.extend(outcome.failed);
            }
        }
        sheet.batch_start = Instant::now();
    }
}
