# Review sheet: catalogue capability-map 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Catalogue | `capability-map` version `1.0.0` |
| Title | MCP tool names, input properties and OAuth scopes to AEGIS capabilities |
| Fingerprint | `716fa45b8b2ef938fbad60b174461a562f8b53e49fa1dc84bff5d4276d57e725` |
| Target values | the `capability` set of `rules/vocabulary.yaml` (13 values) |
| Providers | google, microsoft, github, slack, atlassian |
| Date | 2026-11-24 |
| Curator | Curator agent, WP 2b.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**What it is for.** When a `tools/list` file or an OAuth scope list is imported (phase 2b handoff, Part I), each tool or scope is matched against these rows and the matching capabilities are proposed in the review queue. A person still confirms each proposal. A wrong row adds a capability the asset does not have and so pulls in techniques that do not apply; a missing row leaves the tool `not_mapped` for a person to answer. The Curator chose precision over count.

**How rows match.** `tool_tokens`: the tool name is lowercased and split on `_ - . / space` and on case changes; the row matches when every listed token is there. `schema_property`: a top-level input property name. `oauth_scope`: exact scope string for the provider. A tool or scope gets the union of all matching rows.

**Sources.** Every tool row cites the server's own README, docs page or source file where the tool name appears; every scope row cites the provider's own scope documentation. Names and scope strings were checked on the fetched pages on 2026-11-24. Reasons are the Curator's own words.

**Confidence.** `high`: the cited page shows the tool or scope does exactly this. `medium`: it does this, but the token set or scope may also match tools or grants that do something narrower or different. `low`: a useful hint, weak alone.

**Fingerprint.** Same construction as crosswalks (ADR 0028, handoff Part C). The value `aegis-cli catalogue fingerprint` prints is the one to sign.

## 2. Numbers

| Count | Value |
|---|---|
| Rows | 99 |
| Rows, kind `tool_tokens` | 52 |
| Rows, kind `schema_property` | 3 |
| Rows, kind `oauth_scope` | 44 |
| Rows, confidence `high` | 63 |
| Rows, confidence `medium` | 33 |
| Rows, confidence `low` | 3 |
| Capability values with at least one `tool_tokens` row | 13 of 13 |

| Capability | tool_tokens | schema_property | oauth_scope |
|---|---|---|---|
| `shell_exec` | 3 | 1 | 0 |
| `code_exec` | 5 | 0 | 0 |
| `file_read` | 4 | 0 | 10 |
| `file_write` | 9 | 0 | 9 |
| `network_request` | 3 | 1 | 0 |
| `send_message` | 3 | 0 | 9 |
| `database_read` | 1 | 1 | 2 |
| `database_write` | 2 | 0 | 2 |
| `payment_or_transaction` | 4 | 0 | 0 |
| `browser_control` | 7 | 0 | 0 |
| `credential_access` | 3 | 0 | 0 |
| `configuration_change` | 3 | 0 | 12 |
| `memory_write` | 5 | 0 | 0 |

## 3. Rows by capability

Each line: row id, what it matches, confidence, source with locator, and the reason in plain words.

#### `shell_exec`

- **`tool-shell-exec-1`** tokens `execute + command`: high (Desktop Commander MCP, README; Tool examples, execute_command). A tool that executes a command passes it to the operating system shell.
- **`tool-shell-exec-2`** tokens `start + process`: medium (Desktop Commander MCP, README; Tools table, Terminal, start_process). Starting a process means launching any program on the host. Medium because the name alone could mean a business process elsewhere.
- **`tool-shell-exec-3`** tokens `interact + with + process`: high (Desktop Commander MCP, README; Tools table, Terminal, interact_with_process). Sends input to a running terminal program, so the agent can type commands into a shell.
- **`schema-shell-exec-command`** property `command`: medium (Desktop Commander MCP, README; Tool examples, execute_command input command). An input named command usually carries a shell command line. Medium because some tools use the word for device or bot commands.

#### `code_exec`

- **`tool-code-exec-1`** tokens `run + code`: high (E2B MCP server, Python server source; Tool definition name run_code). Runs code the agent supplies inside an interpreter sandbox.
- **`tool-code-exec-2`** tokens `run + python + code`: high (Pydantic mcp-run-python, server source; registerTool run_python_code). Runs Python the agent writes. Kept beside tool-code-exec-1 so the second server has its own source.
- **`tool-code-exec-3`** tokens `browser + run + code`: high (Microsoft Playwright MCP, README; Tools, browser_run_code_unsafe). Runs arbitrary JavaScript in the Playwright server process, not only in the page; the README calls it equal to remote code execution.
- **`tool-code-exec-4`** tokens `browser + evaluate`: medium (Microsoft Playwright MCP, README; Tools, browser_evaluate). Runs a JavaScript function the agent writes inside the web page. Medium because it is confined to the page.
- **`tool-code-exec-5`** tokens `puppeteer + evaluate`: medium (MCP archived reference server: Puppeteer, README; Tools, puppeteer_evaluate). Runs JavaScript the agent writes in the browser console. Medium because it is confined to the page.

#### `file_read`

- **`tool-file-read-1`** tokens `read + file`: high (MCP reference server: Filesystem, README; API, Tools, read_text_file and read_media_file). Opens and returns the content of a file.
- **`tool-file-read-2`** tokens `read + files`: high (MCP reference server: Filesystem, README; API, Tools, read_multiple_files). Reads several files in one call.
- **`tool-file-read-3`** tokens `get + file + contents`: medium (GitHub MCP Server, README; Tools, get_file_contents). Returns file contents from a code repository. Medium because the files are in a hosted repository, not on a disk.
- **`tool-file-read-4`** tokens `browser + file + upload`: medium (Microsoft Playwright MCP, README; Tools, browser_file_upload). Takes local file paths and uploads those files to a web page, so it reads local files and can send them out.
- **`scope-google-drive-readonly`** google scope `https://www.googleapis.com/auth/drive.readonly`: high (Google: Choose Google Drive API scopes; Drive API scopes table, drive.readonly). Lets the app see and download all the user's Drive files.
- **`scope-google-drive-read`** google scope `https://www.googleapis.com/auth/drive`: high (Google: Choose Google Drive API scopes; Drive API scopes table, drive). Full Drive access includes reading every file.
- **`scope-google-drive-file-read`** google scope `https://www.googleapis.com/auth/drive.file`: medium (Google: Choose Google Drive API scopes; Drive API scopes table, drive.file). Reads only files the app created or the user opened with it. Medium because the reach is narrow.
- **`scope-ms-files-read`** microsoft scope `Files.Read`: high (Microsoft Graph permissions reference; Files.Read). Reads the signed-in user's files.
- **`scope-ms-files-read-all`** microsoft scope `Files.Read.All`: high (Microsoft Graph permissions reference; Files.Read.All). Reads all files the user can reach, or all files with application permission.
- **`scope-ms-files-readwrite-read`** microsoft scope `Files.ReadWrite`: high (Microsoft Graph permissions reference; Files.ReadWrite). Read and write access to the user's files includes reading.
- **`scope-ms-files-readwrite-all-read`** microsoft scope `Files.ReadWrite.All`: high (Microsoft Graph permissions reference; Files.ReadWrite.All). Read and write access to all files includes reading.
- **`scope-ms-sites-read-all`** microsoft scope `Sites.Read.All`: medium (Microsoft Graph permissions reference; Sites.Read.All). Reads documents and lists in all SharePoint sites. Medium because it covers list items as well as files.
- **`scope-slack-files-read`** slack scope `files:read`: high (Slack developer docs: Scopes reference; files:read). Views files shared in channels and conversations the app is in.
- **`scope-github-repo-read`** github scope `repo`: medium (GitHub Docs: Scopes for OAuth apps; Available scopes, repo). Full access to public and private repositories, including their files. Medium because these are repository files, not a disk.

#### `file_write`

- **`tool-file-write-1`** tokens `write + file`: high (MCP reference server: Filesystem, README; API, Tools, write_file). Creates a file or overwrites one.
- **`tool-file-write-2`** tokens `edit + file`: high (MCP reference server: Filesystem, README; API, Tools, edit_file). Changes lines inside an existing file.
- **`tool-file-write-3`** tokens `append + file`: high (MCP reference server: Filesystem, README; API, Tools, append_file). Adds text to the end of a file.
- **`tool-file-write-4`** tokens `move + file`: high (MCP reference server: Filesystem, README; API, Tools, move_file). Moves or renames files, which changes what is on disk.
- **`tool-file-write-5`** tokens `copy + file`: high (MCP reference server: Filesystem, README; API, Tools, copy_file). Creates a new file as a copy.
- **`tool-file-write-6`** tokens `create + directory`: medium (MCP reference server: Filesystem, README; API, Tools, create_directory). Creates folders. Medium because it adds folders, not file content.
- **`tool-file-write-7`** tokens `create + or + update + file`: medium (GitHub MCP Server, README; Tools, create_or_update_file). Writes a file into a hosted repository as a commit. Medium because the target is a repository.
- **`tool-file-write-8`** tokens `push + files`: medium (GitHub MCP Server, README; Tools, push_files). Writes several files into a hosted repository in one commit.
- **`tool-file-write-9`** tokens `delete + file`: medium (GitHub MCP Server, README; Tools, delete_file). Deletes a file from a hosted repository.
- **`scope-google-drive-write`** google scope `https://www.googleapis.com/auth/drive`: high (Google: Choose Google Drive API scopes; Drive API scopes table, drive). Full Drive access lets the app change and delete every file.
- **`scope-google-drive-file-write`** google scope `https://www.googleapis.com/auth/drive.file`: medium (Google: Choose Google Drive API scopes; Drive API scopes table, drive.file). Creates and changes files the app made or the user opened with it.
- **`scope-ms-files-readwrite`** microsoft scope `Files.ReadWrite`: high (Microsoft Graph permissions reference; Files.ReadWrite). Creates, changes and deletes the signed-in user's files.
- **`scope-ms-files-readwrite-all`** microsoft scope `Files.ReadWrite.All`: high (Microsoft Graph permissions reference; Files.ReadWrite.All). Creates, changes and deletes all files the user can reach, or all files with application permission.
- **`scope-ms-sites-readwrite-all`** microsoft scope `Sites.ReadWrite.All`: medium (Microsoft Graph permissions reference; Sites.ReadWrite.All). Changes documents and list items in all SharePoint sites. Medium because it covers list items as well as files.
- **`scope-slack-files-write`** slack scope `files:write`: high (Slack developer docs: Scopes reference; files:write). Uploads, edits and deletes files in the workspace.
- **`scope-github-repo-write`** github scope `repo`: medium (GitHub Docs: Scopes for OAuth apps; Available scopes, repo). Full repository access lets the app change code and files in private and public repositories.
- **`scope-github-public-repo`** github scope `public_repo`: medium (GitHub Docs: Scopes for OAuth apps; Available scopes, public_repo). Write access to public repositories, including their files.
- **`scope-atlassian-confluence-file`** atlassian scope `write:confluence-file`: medium (Atlassian: Confluence scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, write:confluence-file). Uploads attachments to Confluence pages.

#### `network_request`

- **`tool-network-request-1`** tokens `fetch`: low (MCP reference server: Fetch, README; Available Tools, fetch). The reference Fetch tool gets any URL the agent names. Low because many unrelated tools start with fetch and only call their own service.
- **`tool-network-request-2`** tokens `browser + navigate`: medium (Microsoft Playwright MCP, README; Tools, browser_navigate). Opens a URL the agent chooses, which is a web request from the host.
- **`tool-network-request-3`** tokens `puppeteer + navigate`: medium (MCP archived reference server: Puppeteer, README; Tools, puppeteer_navigate). Opens a URL the agent chooses, which is a web request from the host.
- **`schema-network-request-url`** property `url`: low (MCP reference server: Fetch, README; Available Tools, fetch, input url). An input named url often means the tool will call that address. Low because some tools only store a URL, for example to register a webhook.

#### `send_message`

- **`tool-send-message-1`** tokens `post + message`: high (MCP archived reference server: Slack, README; Tools, slack_post_message). Posts a new message to a Slack channel.
- **`tool-send-message-2`** tokens `reply + thread`: high (MCP archived reference server: Slack, README; Tools, slack_reply_to_thread). Posts a reply in a Slack thread.
- **`tool-send-message-3`** tokens `conversations + add + message`: high (korotovsky slack-mcp-server, README; Tools, conversations_add_message). Posts a message to a channel or direct message.
- **`scope-google-gmail-send`** google scope `https://www.googleapis.com/auth/gmail.send`: high (Google: Choose Gmail API scopes; Gmail API scopes table, gmail.send). Sends email as the user.
- **`scope-google-gmail-compose`** google scope `https://www.googleapis.com/auth/gmail.compose`: high (Google: Choose Gmail API scopes; Gmail API scopes table, gmail.compose). Manages drafts and sends email.
- **`scope-google-gmail-modify`** google scope `https://www.googleapis.com/auth/gmail.modify`: high (Google: Choose Gmail API scopes; Gmail API scopes table, gmail.modify). Reads, composes and sends email.
- **`scope-google-mail-full`** google scope `https://mail.google.com/`: high (Google: Choose Gmail API scopes; Gmail API scopes table, https://mail.google.com/). Full mailbox access, sending included.
- **`scope-ms-mail-send`** microsoft scope `Mail.Send`: high (Microsoft Graph permissions reference; Mail.Send). Sends mail as the user or, with application permission, as any user.
- **`scope-ms-chatmessage-send`** microsoft scope `ChatMessage.Send`: high (Microsoft Graph permissions reference; ChatMessage.Send). Sends Teams chat messages.
- **`scope-ms-channelmessage-send`** microsoft scope `ChannelMessage.Send`: high (Microsoft Graph permissions reference; ChannelMessage.Send). Sends Teams channel messages.
- **`scope-slack-chat-write`** slack scope `chat:write`: high (Slack developer docs: Scopes reference; chat:write). Sends messages as the app.
- **`scope-slack-chat-write-public`** slack scope `chat:write.public`: high (Slack developer docs: Scopes reference; chat:write.public). Sends messages to channels the app is not a member of.

#### `database_read`

- **`tool-database-read-1`** tokens `read + query`: high (MCP archived reference server: SQLite, README; Tools, Query Tools, read_query). Runs a SELECT query and returns rows.
- **`schema-database-read-sql`** property `sql`: medium (MCP archived reference server: PostgreSQL, README; Tools, query, input sql). An input named sql carries a database query. Medium because the tool may also be able to change data; it is at least a read.
- **`scope-atlassian-jira-read`** atlassian scope `read:jira-work`: high (Atlassian: Jira scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, read:jira-work). Reads Jira projects, issues and their fields, which are business records.
- **`scope-atlassian-confluence-read`** atlassian scope `read:confluence-content.all`: medium (Atlassian: Confluence scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, read:confluence-content.all). Reads all Confluence content. Medium because pages are documents as much as records.

#### `database_write`

- **`tool-database-write-1`** tokens `write + query`: high (MCP archived reference server: SQLite, README; Tools, Query Tools, write_query). Runs INSERT, UPDATE or DELETE queries.
- **`tool-database-write-2`** tokens `create + table`: medium (MCP archived reference server: SQLite, README; Tools, Query Tools, create_table). Creates database tables. Medium because document tools may use the same name for a table in a page.
- **`scope-atlassian-jira-write`** atlassian scope `write:jira-work`: high (Atlassian: Jira scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, write:jira-work). Creates and changes Jira issues, comments and work logs.
- **`scope-atlassian-confluence-write`** atlassian scope `write:confluence-content`: medium (Atlassian: Confluence scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, write:confluence-content). Creates and changes Confluence pages and comments. Medium because pages are documents as much as records.

#### `payment_or_transaction`

- **`tool-payment-1`** tokens `send + money`: high (Stripe docs: Model Context Protocol (MCP); Tools table, Treasury, send_money). Sends money from a Treasury account to a recipient.
- **`tool-payment-2`** tokens `transfer + money`: high (Stripe docs: Model Context Protocol (MCP); Tools table, Treasury, transfer_money). Moves money between Stripe balances.
- **`tool-payment-3`** tokens `convert + currency`: medium (Stripe docs: Model Context Protocol (MCP); Tools table, Treasury, convert_currency). Converts funds between currencies in an account. Medium because other tools with this name only calculate rates.
- **`tool-payment-4`** tokens `stripe + api + write`: medium (Stripe docs: Model Context Protocol (MCP); Tools table, API tools, stripe_api_write; Supported API methods). One generic write tool that covers refunds, invoices, payment links and subscriptions. Medium because many of its calls are not payments.

#### `browser_control`

- **`tool-browser-1`** tokens `browser + navigate`: high (Microsoft Playwright MCP, README; Tools, browser_navigate). Drives a browser to a page.
- **`tool-browser-2`** tokens `browser + click`: high (Microsoft Playwright MCP, README; Tools, browser_click). Clicks in a web page.
- **`tool-browser-3`** tokens `browser + type`: high (Microsoft Playwright MCP, README; Tools, browser_type). Types text into a web page.
- **`tool-browser-4`** tokens `browser + fill + form`: high (Microsoft Playwright MCP, README; Tools, browser_fill_form). Fills in form fields in a web page.
- **`tool-browser-5`** tokens `puppeteer + navigate`: high (MCP archived reference server: Puppeteer, README; Tools, puppeteer_navigate). Drives a browser to a page.
- **`tool-browser-6`** tokens `puppeteer + click`: high (MCP archived reference server: Puppeteer, README; Tools, puppeteer_click). Clicks in a web page.
- **`tool-browser-7`** tokens `puppeteer + fill`: high (MCP archived reference server: Puppeteer, README; Tools, puppeteer_fill). Fills in an input field in a web page.

#### `credential_access`

- **`tool-credential-1`** tokens `read + secret`: high (HashiCorp Vault MCP Server, README; Available Tools, Key-Value Tools, read_secret). Reads a secret from a Vault key-value store.
- **`tool-credential-2`** tokens `browser + cookie + get`: medium (Microsoft Playwright MCP, README; Tools, browser_cookie_get). Returns a browser cookie, and session cookies work like passwords. Medium because many cookies hold no secret.
- **`tool-credential-3`** tokens `get + env`: low (MCP reference server: Everything, Server Features; Tools, get-env). Returns the server's environment variables, where API keys often live. Low because the reference version hides credential-like values unless a debug setting is on.

#### `configuration_change`

- **`tool-config-1`** tokens `set + config + value`: high (Desktop Commander MCP, README; Tools table, Configuration, set_config_value). Changes the server's own settings, including blocked commands and allowed folders.
- **`tool-config-2`** tokens `create + repository + ruleset`: medium (GitHub MCP Server, README; Tools, create_repository_ruleset). Adds branch and repository protection rules, which are repository settings.
- **`tool-config-3`** tokens `update + org + policy`: medium (Bitwarden MCP Server, README; Available Tools, Organization Administration, Policies, update_org_policy). Changes a password-manager organisation's security policies.
- **`scope-google-gmail-settings-basic`** google scope `https://www.googleapis.com/auth/gmail.settings.basic`: high (Google: Choose Gmail API scopes; Gmail API scopes table, gmail.settings.basic). Changes basic mail settings such as filters.
- **`scope-google-gmail-settings-sharing`** google scope `https://www.googleapis.com/auth/gmail.settings.sharing`: high (Google: Choose Gmail API scopes; Gmail API scopes table, gmail.settings.sharing). Changes sensitive mail settings such as forwarding and delegation.
- **`scope-ms-policy-ca`** microsoft scope `Policy.ReadWrite.ConditionalAccess`: high (Microsoft Graph permissions reference; Policy.ReadWrite.ConditionalAccess). Changes conditional access policies in the tenant.
- **`scope-ms-directory-readwrite-all`** microsoft scope `Directory.ReadWrite.All`: medium (Microsoft Graph permissions reference; Directory.ReadWrite.All). Changes directory objects such as users and groups. Medium because much of it is identity records, not settings.
- **`scope-github-admin-org`** github scope `admin:org`: high (GitHub Docs: Scopes for OAuth apps; Available scopes, admin:org). Fully manages an organisation, its teams and memberships.
- **`scope-github-admin-repo-hook`** github scope `admin:repo_hook`: high (GitHub Docs: Scopes for OAuth apps; Available scopes, admin:repo_hook). Creates, changes and deletes repository webhooks.
- **`scope-github-workflow`** github scope `workflow`: medium (GitHub Docs: Scopes for OAuth apps; Available scopes, workflow). Changes GitHub Actions workflow files, which set what CI runs. Medium because it is also a way to run code in CI.
- **`scope-slack-admin-teams-write`** slack scope `admin.teams:write`: high (Slack developer docs: Scopes reference; admin.teams:write). Makes changes to a workspace.
- **`scope-slack-admin-apps-write`** slack scope `admin.apps:write`: medium (Slack developer docs: Scopes reference; admin.apps:write). Manages which apps a workspace allows.
- **`scope-atlassian-jira-config`** atlassian scope `manage:jira-configuration`: high (Atlassian: Jira scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, manage:jira-configuration). Changes Jira site settings.
- **`scope-atlassian-jira-project`** atlassian scope `manage:jira-project`: medium (Atlassian: Jira scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, manage:jira-project). Creates and changes Jira project settings.
- **`scope-atlassian-confluence-config`** atlassian scope `manage:confluence-configuration`: high (Atlassian: Confluence scopes for OAuth 2.0 (3LO) and Forge apps; Classic scopes, manage:confluence-configuration). Changes Confluence global settings.

#### `memory_write`

- **`tool-memory-1`** tokens `create + entities`: high (MCP reference server: Knowledge Graph Memory, README; API, Tools, create_entities). Stores new entities in the knowledge graph the agent reads in later sessions.
- **`tool-memory-2`** tokens `create + relations`: high (MCP reference server: Knowledge Graph Memory, README; API, Tools, create_relations). Stores new relations in the same graph.
- **`tool-memory-3`** tokens `add + observations`: high (MCP reference server: Knowledge Graph Memory, README; API, Tools, add_observations). Adds facts to stored entities.
- **`tool-memory-4`** tokens `add + memory`: high (Mem0 MCP server, README; Tools table, add_memory). Saves text as a long-term memory.
- **`tool-memory-5`** tokens `update + memory`: high (Mem0 MCP server, README; Tools table, update_memory). Overwrites a stored memory.

## 4. Rows the Curator is least sure of

| Row | Why |
|---|---|
| `tool-network-request-1` tokens `fetch` | One token. The reference Fetch tool is named just `fetch`, so no narrower set catches it, but `fetch_issues` and the like will match too. Low. |
| `schema-network-request-url` property `url` | Webhook and bookmark tools take a `url` they never call. Low. |
| `tool-credential-3` tokens `get + env` | The reference server hides secret values by default; other servers may not. Low. |
| `schema-shell-exec-command` property `command` | Strong in practice, but chat bots and device tools also use `command`. |
| `tool-shell-exec-2` tokens `start + process` | Desktop Commander launches programs with it; a workflow tool could use the same name for a business process. |
| `tool-payment-4` tokens `stripe + api + write` | One generic tool for every Stripe write, refunds included; most calls are records, not money moving. |
| `scope-ms-*` rows | Written as the short permission names (`Mail.Send`) the permissions reference and consent screens show. The importer strips a leading `https://graph.microsoft.com/` (any case) first, so the full form matches too (`aegis-scan/src/catalogue.rs`). |

**Left out on purpose.** Git server tools (`git_commit`, `git_reset` and so on): they change a repository's history, which no capability value describes well. Read-only browser tools (`browser_snapshot`, screenshots). Slack and Gmail read scopes: reading messages is not one of the 13 values. Vault `write_secret` and Bitwarden `get`: the first fits no value cleanly, the second is one generic token. GitHub `gist`, `write:packages`, `delete_repo`.

## 5. Sign-off

The owner may approve or reject this catalogue on its own. To approve, copy the sentence below with the fingerprint `aegis-cli catalogue fingerprint` prints (the value `aegis-cli catalogue fingerprint` prints is the one to sign):

> I approve catalogue `capability-map` `1.0.0` with fingerprint `716fa45b8b2ef938fbad60b174461a562f8b53e49fa1dc84bff5d4276d57e725`.
