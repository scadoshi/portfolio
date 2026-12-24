# Heron

## Headline

My personal server. Every number on this site is its answer: commits from GitHub, lines, tests and lints it measures itself, cached in Steller.

## Category

Production Service

## What It Is

An Axum server that reads GitHub's API for an allowlist of repositories and serves commit counts, stars, languages and last-push dates as JSON, and since 2026-10-01 measures lines, tests and clippy lints itself from a tarball of each repository's default branch, fetched only after a push. Live at `https://api.scadoshi.dev` since 2026-09-29, on a Hetzner box of its own behind a Cloudflare Tunnel, with Steller beside it as the cache.

This site reads `GET /stats` when it builds and again in the browser after each page loads. See "GitHub numbers" and "Source counts" in `../overview.md`.

Named for the great blue heron. It was scotland-server for its first day.

## Where the detail is

Heron keeps its own notes, and they are the source of truth: `~/Developer/heron/context/`, starting at `README.md`. The decisions, the Steller bug and how it was found, and the deploy steps are all there. Nothing here repeats them.

## What the entry on the site leaves out, on purpose

The entry is short. Its counts come from Heron like every other card's, so none are typed into it.

## The demo

`src/heron_demo.rs` holds the scenes and the lines of Heron they quote, `src/components/heron_chart.rs` the curves, and `src/components/heron_demo.rs` draws them. Its figures come from Heron's notes for 2026-10-07. The 24 MB tarball is Zwipe's; the 96 MB peak was measured on the portfolio's, which is 36 MB. The files the excerpts quote are kept whole in `tests/heron/`, and a test checks each against its git blob id in Heron's repository.

## Status

Live. Open work is in `~/Developer/heron/context/progress/todo.md`.

## Repo

~/Developer/heron, github.com/scadoshi/heron
