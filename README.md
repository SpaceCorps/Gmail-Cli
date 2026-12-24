# Gmail CLI: search, read and draft email from your terminal

[![Gmail CLI: search, read and draft email from your terminal](docs/og-image.png)](https://spacecorps.github.io/Gmail-Cli/)

[![Release](https://img.shields.io/github/v/release/SpaceCorps/Gmail-Cli?color=blue&label=version)](https://github.com/SpaceCorps/Gmail-Cli/releases/latest)
[![CI](https://github.com/SpaceCorps/Gmail-Cli/actions/workflows/ci.yml/badge.svg)](https://github.com/SpaceCorps/Gmail-Cli/actions/workflows/ci.yml)
[![Docs](https://img.shields.io/badge/docs-online-success)](https://spacecorps.github.io/Gmail-Cli/)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Gmail CLI** is a command-line client for the [Gmail API](https://developers.google.com/gmail/api). Search a mailbox, read messages and threads, download attachments and write drafts across several Google accounts, from a shell or an AI agent. It has no send command: a person reviews and sends every draft. It is one native Rust binary with YAML or JSON output.

[Install](#installation) · [Quickstart](#quickstart) · [Commands](#command-reference) · [Documentation](https://spacecorps.github.io/Gmail-Cli/) · [AI agent guide](https://spacecorps.github.io/Gmail-Cli/llms.txt)

---

## Highlights

- ⚡ **Single Native Binary**: Written in Rust, with no .NET, Node.js or Python runtime to install.
- 🛡️ **Draft Safety Guarantee**: The CLI strictly creates, updates, and replies to drafts; it never sends emails. All drafts provide a direct Google Mail webcompose link for human verification.
- 🔐 **OS Keystore Integration**: Stores OAuth credentials and refresh tokens securely in native OS vaults (macOS Keychain, Linux Secret Service / libsecret, Windows DPAPI).
- 🤖 **Prompt-Injection Defense**: Demarcates external email content (subjects, bodies, snippets, senders) with standardized delimiters (`--- untrusted email content begins ---`) to protect LLM agents.
- 📂 **Attachment Traversal Protection**: Sanitizes attachment filenames and rejects directory escape attempts (`../`) during extraction.
- 🎯 **Strict Account Scoping**: Requires an explicit `--account <name>` on every mailbox command to prevent accidental cross-account actions.
- 📊 **Machine-Readable Output**: Clean YAML stdout by default, raw JSON via `--json`, and structured error envelopes with stable exit codes.

---

## Installation

### Using Cargo

```bash
cargo install --git https://github.com/SpaceCorps/Gmail-Cli --locked
```

### Pre-built Standalone Binaries

Prebuilt binaries are not attached to the current release yet. Install with Cargo for now (Rust 1.89 or later), and check the [releases page](https://github.com/SpaceCorps/Gmail-Cli/releases) later.

---

## Quickstart

### 1. Authenticate via Google OAuth

Gmail needs your own Google Cloud OAuth client. `gmail setup` walks you through creating one, then `gmail login` opens the browser for consent and saves the credentials in your OS vault:

```bash
# Print the Google Cloud walkthrough without storing anything
gmail setup --show

# Store the OAuth client (prompts, or pass both values)
gmail setup
gmail setup --client-id "$CLIENT_ID" --client-secret "$CLIENT_SECRET"

# Log in to a Google account and name it "work"
gmail login work

# Search and read only, without draft access
gmail login personal --scope-profile read
```

> **Note on 7-Day Expiration:** Google Cloud projects with "Testing" publishing status automatically expire refresh tokens after exactly 7 days. Move your Google Cloud app status to **"In Production"** to avoid weekly token expiration.

### 2. Search Messages

```bash
# Search unread messages
gmail search "is:unread newer_than:7d" --account work

# Limit the number of results (default 20)
gmail search "from:boss@example.com" --limit 5 --account work

# One entry per conversation, inbox only
gmail search --label INBOX --group-threads --account work
```

### 3. Read Messages & Threads

```bash
# Read message content with untrusted boundary protection
gmail message get 18e4f1a2b3c4d5e6 --account work

# Inspect an entire conversation thread
gmail thread get 18e4f1a2b3c4d5e6 --account work

# List a message's attachments, then download them all
gmail message attachments 18e4f1a2b3c4d5e6 --account work
gmail attachment download 18e4f1a2b3c4d5e6 --all --out-dir ./downloads --account work
```

### 4. Create and Reply to Drafts

```bash
# Create a new draft (created, never sent!)
gmail draft create --to "partner@example.com" --subject "Project Update" --body ./body.md --account work

# Compose a draft reply (auto-populates In-Reply-To and References)
gmail draft reply 18e4f1a2b3c4d5e6 --body-text "Confirmed, see you there." --account work

# Reply-All to all thread participants
gmail draft reply 18e4f1a2b3c4d5e6 --all --body-text "Acknowledged by team." --account work
```

`--body` takes a file path (Markdown by default) or `-` for stdin. Use `--body-text` for a short literal text.

---

## Command Reference

Every mailbox command requires `--account <name>` (short `-a <name>`). There is no default account.

### Setup & Accounts

| Command | Description |
|:---|:---|
| `gmail setup` | Store your Google Cloud OAuth client, with a walkthrough |
| `gmail login [name]` | Log in to a Google account in the browser and store its credentials |
| `gmail account list [--check]` | List configured accounts and their token status |
| `gmail account test <name>` | Verify one account's credentials against Google |
| `gmail account reauth <name>` | Re-run consent for an existing account |
| `gmail account remove <name>` | Revoke the grant at Google and delete the local credentials |
| `gmail doctor` | Diagnose configuration, credentials and connectivity |

### Mailbox Operations

| Command | Description |
|:---|:---|
| `gmail search <query> [--limit <n>]` | Search messages; returns headers and a snippet |
| `gmail message get <id>` | Fetch one message (`--body markdown`, `text`, `html`, `none` or `snippet`) |
| `gmail message attachments <id>` | List a message's attachments without downloading them |
| `gmail thread get <id>` | Retrieve an entire conversation thread with message chain |
| `gmail attachment download <msg-id> --all` | Download attachments with path sanitization (or pick with `--attachment-id` or `--name`) |
| `gmail label list` | List all system and user mailbox labels |

### Draft Operations (Draft Safety Guarantee)

| Command | Description |
|:---|:---|
| `gmail draft create --to <t> --subject <s> --body <file>` | Create a new draft message |
| `gmail draft reply <msg-id> --body <file> [--all]` | Compose a reply draft with RFC 5322 threading |
| `gmail draft list` | List existing drafts |
| `gmail draft get <draft-id>` | Inspect an existing draft message |
| `gmail draft update <draft-id> --body <file>` | Update an existing draft's contents |
| `gmail draft delete <draft-id>` | Delete a draft message |

---

## Output Formats & AI Agent Readiness

Commands format stdout as clean YAML by default. Pass `--json` when parsing outputs with `jq`, Python, or LLM agent tool-calling loops:

```bash
gmail search "is:unread" --account work --json | jq '.messages[0].snippet'
```

### Machine-Readable Error Envelopes

Errors are output to `stderr` as structured envelopes with stable exit codes:

```json
{
  "error": "OAuth refresh token invalid or revoked",
  "code": "auth_required",
  "remediation": "Re-authenticate by running 'gmail account reauth work'. Note: Google Cloud projects in 'Testing' status expire refresh tokens after 7 days; switch to 'In Production' to avoid weekly expiry."
}
```

| Exit Code | Error Symbol | Description |
|:---|:---|:---|
| `0` | `ok` | Command completed successfully |
| `1` | `error` | General or unclassified error |
| `2` | `network` | Network connectivity failure (retry with backoff) |
| `3` | `auth_required` | Authentication missing, invalid, or expired |
| `4` | `not_found` | Requested message, thread, draft, or attachment not found |
| `5` | `rate_limited` | Google API rate limit reached (HTTP 429 / 403 quota) |
| `6` | `invalid_input` | Parameter schema or argument validation failed |
| `7` | `no_account` | Specified account not configured in keystore |

### Agent Discovery

Inspect built-in agent manuals directly from the CLI:

```bash
gmail agent-readme          # Human-readable markdown guide
gmail agent-readme --json   # Machine-readable schemas and rules
```

For web-based LLMs and crawlers, refer to [llms.txt](https://spacecorps.github.io/Gmail-Cli/llms.txt) and [llms-full.txt](https://spacecorps.github.io/Gmail-Cli/llms-full.txt).

---

## Configuration & Environment Variables

| Variable | Description | Default |
|:---|:---|:---|
| `GMAIL_CONFIG_DIR` | Custom directory path for `config.yaml` | `~/.config/gmail-cli` (or OS equivalent) |
| `GMAIL_SECRET_STORE` | Force specific credential store: `keychain`, `libsecret`, `dpapi`, `plaintext` | Auto-detected |
| `GMAIL_ALLOW_PLAINTEXT_STORE` | Set to `1` to allow a chmod 0600 file store on headless Linux | `0` |
| `GMAIL_API_URL` | Override Gmail REST base URL (useful for testing against mocks) | `https://gmail.googleapis.com` |
| `GMAIL_TOKEN_URL` | Override OAuth token exchange URL | `https://oauth2.googleapis.com/token` |

---

## More SpaceCorps tools

| Tool | What it does |
|:---|:---|
| [Notify CLI](https://github.com/SpaceCorps/Notify-Cli) | Send notifications to Slack webhooks, email, system alerts and message boxes. |
| [HeyReach CLI](https://github.com/SpaceCorps/Heyreach-Cli) | LinkedIn lead generation and campaign automation with HeyReach. |
| [open-apply](https://github.com/SpaceCorps/open-apply) | Run a job search with an AI agent: find postings, prepare materials, track replies. |
| [open-agents](https://github.com/SpaceCorps/open-agents) | One interface over seven coding-agent CLIs, with memory between runs. |

See [all SpaceCorps repositories](https://github.com/SpaceCorps). Built by [SpaceCorps](https://spacecorps.tech), the team behind the [Space3d](https://github.com/SpaceCorps/Space3d) game engine and the space MMO [SpaceCorps 2027](https://play.spacecorps.tech/).

---

## Contributing & License

Ported from the original .NET console utility by [Niels Bosma](https://github.com/nielsbosma/Gmail.Console).

Maintained by [SpaceCorps](https://github.com/SpaceCorps). Released under the [MIT License](LICENSE).
