//! A client that answers posts itself, with the app's own errors.

use std::cell::RefCell;
use std::future;

use dioxus::fullstack::reqwest::{self, StatusCode};

use super::action_object::{ActionId, ActionObject};

/// What goes wrong in Halo during an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Trouble {
    /// Nothing: every post is taken.
    None,
    /// This ticket does not exist, so a post with an action of it gets a 404.
    MissingTicket(u32),
    /// The first post gets a 504.
    FirstPostTimesOut,
}

/// What Halo answers a post.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reply {
    /// The actions are in.
    Accepted,
    /// 404: a ticket is missing.
    NotFound,
    /// 504: no telling whether the actions are in.
    Timeout,
}

impl Reply {
    /// What the app's client makes of it.
    fn result(self) -> Result<(), PostError> {
        let body = String::new();
        match self {
            Self::Accepted => Ok(()),
            Self::NotFound => Err(PostError::TicketNotFound { body }),
            Self::Timeout => Err(PostError::Rejected {
                status: StatusCode::GATEWAY_TIMEOUT,
                body,
            }),
        }
    }
}

/// One request and its reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Post {
    /// The actions it held.
    pub ids: Vec<ActionId>,
    /// What Halo answered.
    pub reply: Reply,
}

/// Stands in for the app's client and for Halo behind it, and keeps every post.
#[derive(Debug)]
pub(crate) struct ActionClient {
    trouble: Trouble,
    posts: RefCell<Vec<Post>>,
}

impl ActionClient {
    /// A client whose Halo has this `trouble`.
    pub(crate) fn new(trouble: Trouble) -> Self {
        Self {
            trouble,
            posts: RefCell::default(),
        }
    }

    /// Every post, in order.
    pub(crate) fn into_posts(self) -> Vec<Post> {
        self.posts.into_inner()
    }

    /// Posts `action_objects` in one request.
    ///
    /// # Errors
    ///
    /// A [`PostError`] saying why Halo did not take the batch.
    pub(crate) async fn post_action_objects(
        &self,
        action_objects: &[ActionObject],
    ) -> Result<(), PostError> {
        future::ready(self.answer(action_objects)).await
    }

    /// Halo's answer to a post, which is kept.
    fn answer(&self, action_objects: &[ActionObject]) -> Result<(), PostError> {
        let mut posts = self.posts.borrow_mut();
        let reply = match self.trouble {
            Trouble::MissingTicket(ticket)
                if action_objects.iter().any(|a| a.ticket_id == ticket) =>
            {
                Reply::NotFound
            }
            Trouble::FirstPostTimesOut if posts.is_empty() => Reply::Timeout,
            Trouble::None | Trouble::MissingTicket(_) | Trouble::FirstPostTimesOut => {
                Reply::Accepted
            }
        };
        posts.push(Post {
            ids: action_objects.iter().map(ActionObject::action_id).collect(),
            reply,
        });
        reply.result()
    }
}

/// The error type of an action whose ticket Halo answered 404 for.
pub(crate) const TICKET_NOT_FOUND: &str = "Ticket not found";

/// Why Halo did not take a batch of actions.
#[derive(Debug)]
#[expect(
    dead_code,
    reason = "the stand-in never fails to be reached or to sign in"
)]
pub(crate) enum PostError {
    /// Halo answered 404: the ticket the actions belong to does not exist.
    TicketNotFound {
        /// The reply's body.
        body: String,
    },
    /// Halo answered with any other error status.
    Rejected {
        /// The reply's status.
        status: StatusCode,
        /// The reply's body.
        body: String,
    },
    /// No reply came within the request timeout. Halo may still have stored the batch.
    Timeout(reqwest::Error),
    /// The request could not be sent or its reply could not be read.
    Network(reqwest::Error),
    /// No token could be had to send the request with.
    Auth(anyhow::Error),
}

impl PostError {
    #[expect(dead_code, reason = "nothing is sent")]
    fn from_send(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout(error)
        } else {
            Self::Network(error)
        }
    }

    /// The error type `retry.csv` and `summary.json` show for the failed actions.
    pub(crate) fn error_type(&self) -> &'static str {
        match self {
            Self::TicketNotFound { .. } => TICKET_NOT_FOUND,
            Self::Rejected { status, .. } => match *status {
                StatusCode::BAD_REQUEST => "Validation error",
                StatusCode::UNAUTHORIZED => "Authentication error",
                StatusCode::GATEWAY_TIMEOUT => "Gateway timeout",
                StatusCode::INTERNAL_SERVER_ERROR => "Server error",
                _ => "Unknown error",
            },
            Self::Timeout(_) => "Request timeout",
            Self::Network(_) => "Network error",
            Self::Auth(_) => "Authentication error",
        }
    }
}

impl std::fmt::Display for PostError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TicketNotFound { body } => write!(f, "status 404, ticket not found: {body}"),
            Self::Rejected { status, body } => write!(f, "status {status}, error: {body}"),
            Self::Timeout(e) => write!(f, "no reply within the request timeout: {e}"),
            Self::Network(e) => write!(f, "network error: {e}"),
            Self::Auth(e) => write!(f, "authentication failed: {e:#}"),
        }
    }
}

impl std::error::Error for PostError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Timeout(e) | Self::Network(e) => Some(e),
            Self::Auth(e) => Some(e.as_ref()),
            Self::TicketNotFound { .. } | Self::Rejected { .. } => None,
        }
    }
}
