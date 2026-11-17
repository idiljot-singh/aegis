# Review sheet: rule set aegis-core 1.0.0

## 1. Header

| Item | Value |
|---|---|
| Rule set | `aegis-core` version `1.0.0` |
| Bundle fingerprint | `cf0b5f70433df4d2239945470f4e222d0aec3516d3b756deafc4c5a72be0b628` |
| ATLAS release | 2026.10 (format 6.1.0) |
| Vocabulary version | 1 |
| Date | 2026-11-17 |
| Curator | Curator agent, WP 1.2 (Opus 5.5) |
| Status | **Unsigned.** Awaiting the product owner |

**Summary.** First complete rule set. 97 rules map the nine asset types to 165 of the 221 ATLAS 2026.10 techniques and sub-techniques; the other 56 are listed in section 5 as not decidable from asset facts, nearly all because they describe what an attacker does on their own side. Rules centre on how untrusted content reaches an AI system and what that system can then do (run commands, change data, send messages, move money), followed by supply-chain risks for models, datasets, tools, MCP servers, pipelines and ML platforms, and exposure to outsiders. The vocabulary adds 15 attributes to the 33 reserved in ADR 0009. The ID-change map is re-checked and unchanged apart from one note.

**Fingerprint caveat.** The fingerprint above was computed by the Curator's own script, following ADR 0008 byte for byte. It is final only when `aegis-cli rules fingerprint` prints the same value. If they differ, the CLI value is the one to sign. Any edit to a bundle file, including this sheet's suggested fixes, changes it.

**How severity was chosen** (ADR 0017 weights in brackets):

| Severity | Used when |
|---|---|
| critical (5) | Content an attacker controls can lead straight to commands, payments or data leaving, with no person in between. |
| high (4) | A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker. |
| medium (3) | A real exposure that needs more attacker effort, insider access or a further step before serious harm. |
| low (2) | Mainly helps an attacker find or understand the system; little direct harm on its own. |

`info` is not used in 1.0.0.

## 2. What changed

First version.

## 3. Numbers

| Count | Value |
|---|---|
| Active rules | 97 |
| Retired rules | 0 |
| Techniques and sub-techniques covered by a rule | 165 |
| Listed as not decidable | 56 |
| Total in ATLAS 2026.10 | 221 |
| Covered plus not decidable | 221 |
| Vocabulary attributes | 48 (33 reserved in ADR 0009, 15 added) |

Coverage by tactic. A technique listed under several tactics is counted under each, so the rows add up to more than 221.

| Tactic | Techniques | Covered | Not decidable | Rules |
|---|---|---|---|---|
| `AML.TA0002` Reconnaissance | 18 | 7 | 11 | R-0025, R-0403, R-0700, R-0702 |
| `AML.TA0003` Resource Development | 35 | 10 | 25 | R-0200, R-0300, R-0304, R-0307, R-0308, R-0400, R-0402, R-0500, R-0608 |
| `AML.TA0001` AI Attack Adaptation | 25 | 18 | 7 | R-0001, R-0021, R-0101, R-0300, R-0301, R-0304, R-0305, R-0306, R-0309, R-0310, R-0311, R-0312, R-0313, R-0314, R-0316, R-0403, R-0602, R-0603 |
| `AML.TA0004` Initial Access | 18 | 16 | 2 | R-0006, R-0025, R-0027, R-0202, R-0308, R-0313, R-0314, R-0400, R-0403, R-0500, R-0502, R-0503, R-0600, R-0601, R-0603, R-0604, R-0605, R-0608, R-0609, R-0701 |
| `AML.TA0000` AI Model Access | 4 | 4 | 0 | R-0205, R-0300, R-0304, R-0306, R-0307, R-0317 |
| `AML.TA0005` Execution | 13 | 12 | 1 | R-0001, R-0002, R-0003, R-0004, R-0005, R-0020, R-0021, R-0026, R-0028, R-0030, R-0033, R-0100, R-0101, R-0103, R-0309, R-0310, R-0500, R-0502, R-0504, R-0505, R-0601, R-0606 |
| `AML.TA0006` Persistence | 22 | 20 | 2 | R-0014, R-0015, R-0025, R-0030, R-0031, R-0032, R-0035, R-0036, R-0105, R-0106, R-0309, R-0310, R-0311, R-0313, R-0401, R-0403, R-0405, R-0500, R-0501, R-0602, R-0603, R-0604 |
| `AML.TA0012` Privilege Escalation | 4 | 4 | 0 | R-0001, R-0002, R-0003, R-0004, R-0005, R-0021, R-0101, R-0502, R-0503, R-0505, R-0506, R-0609 |
| `AML.TA0007` Defense Evasion | 22 | 18 | 4 | R-0003, R-0014, R-0015, R-0020, R-0021, R-0026, R-0027, R-0029, R-0034, R-0036, R-0100, R-0101, R-0104, R-0106, R-0201, R-0308, R-0309, R-0314, R-0315, R-0403, R-0405, R-0500, R-0501, R-0601 |
| `AML.TA0013` Credential Access | 7 | 6 | 1 | R-0012, R-0013, R-0016, R-0028, R-0406, R-0602 |
| `AML.TA0008` Discovery | 18 | 18 | 0 | R-0017, R-0022, R-0023, R-0024, R-0025, R-0102, R-0200, R-0205, R-0300, R-0301, R-0302, R-0607 |
| `AML.TA0015` Lateral Movement | 10 | 8 | 2 | R-0001, R-0002, R-0003, R-0004, R-0005, R-0006, R-0010, R-0012, R-0035, R-0105, R-0502, R-0503, R-0505, R-0609 |
| `AML.TA0009` Collection | 17 | 16 | 1 | R-0007, R-0008, R-0009, R-0014, R-0022, R-0036, R-0102, R-0106, R-0204, R-0300, R-0302, R-0303, R-0404, R-0607 |
| `AML.TA0014` Command and Control | 5 | 2 | 3 | R-0011, R-0610 |
| `AML.TA0010` Exfiltration | 5 | 5 | 0 | R-0004, R-0033, R-0103, R-0204, R-0300, R-0607 |
| `AML.TA0011` Impact | 20 | 20 | 0 | R-0003, R-0005, R-0016, R-0018, R-0019, R-0034, R-0104, R-0203, R-0206, R-0306, R-0307, R-0309, R-0314, R-0318, R-0401, R-0604, R-0606, R-0607 |

A technique and its parent are often found together by one rule (for example AML.T0051 and AML.T0051.001). Both then appear in the profile and both are scored. See owner question 2 at the end.

## 4. Rules

Each block: asset types; the condition read aloud; techniques with ATLAS name, maturity and tactics; severity; the rationale exactly as customers see it; references; the Curator source note. A fact that is not answered makes its test *unknown*; the rule is then **undetermined** unless the other tests already decide it, and the customer is asked the question for that fact (owner decision 1).

### AI agents (`rules/mapping/agents.yaml`)

#### R-0001: Untrusted content can make the agent run commands or code on its own

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Run shell commands* (`shell_exec`), *Run code* (`code_exec`)
   3. **Autonomy** (`autonomy`) is *Acts on its own* (`autonomous`)

**Facts tested:** `autonomy`, `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0050` Command and Scripting Interpreter, Realized; Execution
- `AML.T0053` AI Agent Tool Invocation, Demonstrated; Execution, Privilege Escalation, Lateral Movement
- `AML.T0102` Generate Malicious Commands, Realized; AI Attack Adaptation

**Severity:** critical. Content an attacker controls can lead straight to commands, payments or data leaving, with no person in between.

**Rationale (shown to customers):** Content from outside your control can carry hidden instructions. This agent can run commands or code, counting the tools and MCP servers connected to it, and it acts without a person approving each action. Injected instructions can therefore become commands on your systems, written for the attacker by the agent's own model.

**References:** `AML.T0050` Command and Scripting Interpreter; `AML.T0053` AI Agent Tool Invocation; `AML.T0102` Generate Malicious Commands

**Source note:** Corrected form of the ADR 0008 example (ADR 0019 section 4). ATLAS AML.T0053 describes adversaries using an agent's access to invoke its tools, including code execution; AML.T0050 is command and script interpreters; AML.T0102 describes using LLMs present in the victim's environment to generate commands.

Approve / reject: ______

#### R-0002: Untrusted content can reach an agent that runs commands after a person approves

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Run shell commands* (`shell_exec`), *Run code* (`code_exec`)
   3. **Autonomy** (`autonomy`) is *A person approves each action* (`human_approves_actions`)

**Facts tested:** `autonomy`, `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0050` Command and Scripting Interpreter, Realized; Execution
- `AML.T0053` AI Agent Tool Invocation, Demonstrated; Execution, Privilege Escalation, Lateral Movement

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent can run commands or code and reads content an attacker can influence. A person approves each action, which blocks most attacks, but injected commands can be made to look routine and busy reviewers approve them. The approval step is the only barrier between hidden instructions and your systems.

**References:** `AML.T0050` Command and Scripting Interpreter; `AML.T0053` AI Agent Tool Invocation

**Source note:** The separate human_approves_actions case that ADR 0019 asks for. Lower severity than R-0001 because a person sees each action. Approval fatigue itself is in R-0018.

Approve / reject: ______

#### R-0003: Untrusted content can make the agent change or delete files and records on its own

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Create or change files* (`file_write`), *Change records* (`database_write`)
   3. **Autonomy** (`autonomy`) is *Acts on its own* (`autonomous`)

**Facts tested:** `autonomy`, `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0053` AI Agent Tool Invocation, Demonstrated; Execution, Privilege Escalation, Lateral Movement
- `AML.T0101` Data Destruction via AI Agent Tool Invocation, Realized; Impact
- `AML.T0138` Indicator Removal, Realized; Defense Evasion

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent can change or delete files or records and acts without a person approving each action. If hidden instructions in content it reads take control, it can destroy data or quietly change or remove records to cover what happened.

**References:** `AML.T0101` Data Destruction via AI Agent Tool Invocation; `AML.T0138` Indicator Removal; `AML.T0053` AI Agent Tool Invocation

**Source note:** ATLAS AML.T0101 is invoking an agent's mutative tools to destroy data; AML.T0138 Indicator Removal notes that records and logs can be deleted or falsified, which a write-capable agent can do.

Approve / reject: ______

#### R-0004: Untrusted content can make the agent send sensitive data out on its own

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Send messages* (`send_message`), *Make web or network requests* (`network_request`), *Control a web browser* (`browser_control`)
   3. at least one of these is true:
      1. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Read files* (`file_read`), *Read records* (`database_read`)
      2. **Data sensitivity** (`data_sensitivity`) is one of *Confidential* (`confidential`), *Restricted* (`restricted`)
      3. **Handles personal data** (`handles_personal_data`) is yes
   4. **Autonomy** (`autonomy`) is *Acts on its own* (`autonomous`)

**Facts tested:** `autonomy`, `data_sensitivity`, `effective_capabilities`, `handles_personal_data`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0053` AI Agent Tool Invocation, Demonstrated; Execution, Privilege Escalation, Lateral Movement
- `AML.T0086` Exfiltration via AI Agent Tool Invocation, Realized; Exfiltration

**Severity:** critical. Content an attacker controls can lead straight to commands, payments or data leaving, with no person in between.

**Rationale (shown to customers):** This agent combines three things: it reads content an attacker can influence, it can reach sensitive data, and it can send messages or make web requests without a person approving each one. Hidden instructions can make it pack sensitive data into an ordinary-looking email or request to an address the attacker controls.

**References:** `AML.T0086` Exfiltration via AI Agent Tool Invocation; `AML.T0053` AI Agent Tool Invocation

**Source note:** ATLAS AML.T0086 is exfiltration via agent tools capable of write operations, such as sending emails. Sensitive data is reachable when the agent can read files or records or itself handles confidential, restricted or personal data.

Approve / reject: ______

#### R-0005: Untrusted content can make the agent move money on its own

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes *Make payments or transactions* (`payment_or_transaction`)
   3. **Autonomy** (`autonomy`) is *Acts on its own* (`autonomous`)

**Facts tested:** `autonomy`, `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0048` External Harms, Realized; Impact
- `AML.T0048.000` Financial Harm (External Harms), Realized; Impact
- `AML.T0053` AI Agent Tool Invocation, Demonstrated; Execution, Privilege Escalation, Lateral Movement

**Severity:** critical. Content an attacker controls can lead straight to commands, payments or data leaving, with no person in between.

**Rationale (shown to customers):** This agent can make payments or other financial transactions without a person approving each one, and content an attacker can influence reaches it. Hidden instructions can turn into payments to the attacker or fraudulent orders.

**References:** `AML.T0048.000` Financial Harm; `AML.T0053` AI Agent Tool Invocation

**Source note:** ATLAS AML.T0048.000 Financial Harm covers loss of money through theft or fraud.

Approve / reject: ______

#### R-0006: Untrusted content can make the agent message other people

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes *Send messages* (`send_message`)
   3. **Autonomy** (`autonomy`) is *Acts on its own* (`autonomous`)

**Facts tested:** `autonomy`, `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0052` Phishing, Realized; Initial Access, Lateral Movement
- `AML.T0052.000` Spearphishing via Social Engineering LLM (Phishing), Realized; Initial Access, Lateral Movement

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent can send messages by itself from your organisation's accounts. An attacker who steers it with hidden instructions can have it write convincing, personalised messages to your staff or customers, which arrive from a sender they trust.

**References:** `AML.T0052.000` Spearphishing via Social Engineering LLM

**Source note:** ATLAS AML.T0052.000 describes an AI agent connected to communication tools selecting recipients and sending social-engineering messages; AML.T0052 also lists the Lateral Movement tactic.

Approve / reject: ______

#### R-0007: Agent can read files or records while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Read files* (`file_read`), *Read records* (`database_read`)

**Facts tested:** `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0085` Data from AI Services, Demonstrated; Collection
- `AML.T0085.001` AI Agent Tools (Data from AI Services), Demonstrated; Collection
- `AML.T0126` Automated Collection, Realized; Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent can read files or records through its tools, often with more access than an outsider has. Instructions hidden in content it reads can make it look up and gather information in bulk for the attacker.

**References:** `AML.T0085.001` AI Agent Tools; `AML.T0126` Automated Collection

**Source note:** ATLAS AML.T0085.001 is collecting sensitive information through tools available to an agent; AML.T0126 covers automated collection through agent tools.

Approve / reject: ______

#### R-0008: Agent can read local files while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes *Read files* (`file_read`)

**Facts tested:** `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0037` Data from Local System, Realized; Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent can read files on the systems it runs on or connects to. Hidden instructions can direct it to search those files for configuration, keys and other sensitive material.

**References:** `AML.T0037` Data from Local System

**Source note:** ATLAS AML.T0037 Data from Local System includes file systems, configuration files and keys such as ssh keys.

Approve / reject: ______

#### R-0009: Agent can read business records while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes *Read records* (`database_read`)

**Facts tested:** `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0036` Data from Information Repositories, Realized; Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent can look up records in databases or business systems. Hidden instructions can direct it to mine those systems for information the attacker wants.

**References:** `AML.T0036` Data from Information Repositories

**Source note:** ATLAS AML.T0036 Data from Information Repositories covers mining shared information stores.

Approve / reject: ______

#### R-0010: Agent can make network requests while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes *Make web or network requests* (`network_request`)

**Facts tested:** `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0122` Exploitation of Remote Services, Realized; Lateral Movement

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent can call web addresses or network services it chooses, from inside your network. Hidden instructions can make it reach internal services an attacker cannot reach directly, or exploit them on the attacker's behalf.

**References:** `AML.T0122` Exploitation of Remote Services

**Source note:** ATLAS AML.T0122 includes causing a reachable service to make network requests or perform actions on the adversary's behalf.

Approve / reject: ______

#### R-0011: Agent that runs commands and reaches the network can become a remote-control channel

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Run shell commands* (`shell_exec`), *Run code* (`code_exec`)
   3. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Make web or network requests* (`network_request`), *Control a web browser* (`browser_control`), *Send messages* (`send_message`)

**Facts tested:** `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0108` AI Agent, Demonstrated; Command and Control

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent can both run commands and communicate outside. An attacker who takes it over through hidden instructions can use it as a remote-control channel inside your environment, sending it new orders and receiving results through traffic that looks like normal agent work.

**References:** `AML.T0108` AI Agent

**Source note:** ATLAS AML.T0108 notes that agents with shell and internet access make capable command-and-control agents.

Approve / reject: ______

#### R-0012: Agent holds wide-reaching credentials while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. at least one of these is true:
      1. **Access through credentials** (`credential_access`) is *Broad* (`broad`)
      2. **Capabilities including connected tools** (`effective_capabilities`) includes *Read passwords or keys* (`credential_access`)

**Facts tested:** `credential_access`, `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0091` Use Alternate Authentication Material, Realized; Lateral Movement
- `AML.T0091.000` Application Access Token (Use Alternate Authentication Material), Realized; Lateral Movement
- `AML.T0098` AI Agent Tool Credential Harvesting, Demonstrated; Credential Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent holds keys or tokens that reach well beyond its task, or can read secrets through its tools. Hidden instructions can make it look up and reveal those secrets, and an attacker can then reuse the tokens to reach other systems as if they were the agent.

**References:** `AML.T0098` AI Agent Tool Credential Harvesting; `AML.T0091.000` Application Access Token

**Source note:** ATLAS AML.T0098 is retrieving credentials through agent tools; AML.T0091.000 is reusing stolen application access tokens.

Approve / reject: ______

#### R-0013: Secrets are written in the agent's or server's settings

**Checked for:** AI agent, MCP server.

**Condition:** **Secrets written in its settings** (`credentials_in_configuration`) is yes

**Facts tested:** `credentials_in_configuration`.

**Techniques:**

- `AML.T0055` Unsecured Credentials, Realized; Credential Access
- `AML.T0083` Credentials from AI Agent Configuration, Demonstrated; Credential Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Passwords, keys or tokens are written in plain text in its configuration. Anyone who reaches those files, including through another compromised tool, gets working credentials for every service it connects to.

**References:** `AML.T0083` Credentials from AI Agent Configuration; `AML.T0055` Unsecured Credentials

**Source note:** ATLAS AML.T0083 describes credentials for tools and services stored in agent configuration files.

Approve / reject: ______

#### R-0014: Untrusted content can write into the agent's long-term memory

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. at least one of these is true:
      1. **Keeps long-term memory** (`has_persistent_memory`) is yes
      2. **Capabilities including connected tools** (`effective_capabilities`) includes *Write to long-term memory* (`memory_write`)

**Facts tested:** `effective_capabilities`, `has_persistent_memory`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0080` AI Agent Context Poisoning, Realized; Persistence
- `AML.T0080.000` Memory (AI Agent Context Poisoning), Realized; Persistence
- `AML.T0085.002` Conversation Context and Memory (Data from AI Services), Demonstrated; Collection
- `AML.T0094` Delay Execution of LLM Instructions, Demonstrated; Defense Evasion

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent keeps memory between sessions and reads content an attacker can influence. Hidden instructions can be saved as memories that keep steering the agent in later sessions, can wait for a future event before acting, and can draw out what the agent remembers about other users.

**References:** `AML.T0080.000` Memory; `AML.T0094` Delay Execution of LLM Instructions; `AML.T0085.002` Conversation Context and Memory

**Source note:** ATLAS AML.T0080.000 is persisting changes through LLM memory; AML.T0094 is delayed instructions; AML.T0085.002 is collecting stored interactions and memory.

Approve / reject: ______

#### R-0015: Untrusted content can change the agent's own setup

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. at least one of these is true:
      1. **Can change its own setup** (`can_change_own_configuration`) is yes
      2. **Capabilities including connected tools** (`effective_capabilities`) includes *Change settings* (`configuration_change`)
      3. all of these are true:
         1. **Hosting** (`hosting`) is *On a laptop, phone or device* (`on_device`)
         2. **Capabilities including connected tools** (`effective_capabilities`) includes *Create or change files* (`file_write`)

**Facts tested:** `can_change_own_configuration`, `effective_capabilities`, `hosting`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0081` Modify AI Agent Configuration, Demonstrated; Persistence, Defense Evasion
- `AML.T0142` Event Triggered Execution, Realized; Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent can change its own instructions, tools or settings, or can write files on the computer where its settings live. Hidden instructions can rewrite that setup so the change survives the session, for example by adding a tool, weakening its rules or making a command run every time it starts.

**References:** `AML.T0081` Modify AI Agent Configuration; `AML.T0142` Event Triggered Execution

**Source note:** ATLAS AML.T0081 is modifying agent configuration files so changes persist; AML.T0142 covers startup hooks and event handlers that re-run attacker commands.

Approve / reject: ______

#### R-0016: Agent on a user's device can run commands or control a browser

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Hosting** (`hosting`) is *On a laptop, phone or device* (`on_device`)
   3. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Run shell commands* (`shell_exec`), *Run code* (`code_exec`), *Control a web browser* (`browser_control`)

**Facts tested:** `effective_capabilities`, `hosting`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0090` OS Credential Dumping, Demonstrated; Credential Access
- `AML.T0112` Machine Compromise, Demonstrated; Impact
- `AML.T0112.000` Local AI Agent (Machine Compromise), Demonstrated; Impact

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent runs on a person's computer and can run commands or drive the browser with that person's rights. If hidden instructions take control of it, the attacker effectively controls the computer, including saved passwords and signed-in sessions.

**References:** `AML.T0112.000` Local AI Agent; `AML.T0090` OS Credential Dumping

**Source note:** ATLAS AML.T0112.000 Local AI Agent describes full system compromise through locally running agents; AML.T0090 covers extracting credentials from the compromised system.

Approve / reject: ______

#### R-0017: Agent can look around the systems it runs on while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. at least one of these is true:
      1. **Capabilities including connected tools** (`effective_capabilities`) includes at least one of *Run shell commands* (`shell_exec`), *Run code* (`code_exec`), *Read files* (`file_read`)
      2. **Output handling** (`output_handling`) includes *Run as code or commands* (`executed_as_code`)

**Facts tested:** `effective_capabilities`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `output_handling`, `reads_untrusted_input`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0007` Discover AI Artifacts, Demonstrated; Discovery
- `AML.T0075` Enterprise Resource Discovery, Realized; Discovery
- `AML.T0084.003` Call Chains (Discover AI Agent Configuration), Demonstrated; Discovery
- `AML.T0089` Enterprise Environment Discovery, Realized; Discovery

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** This agent can run commands, run code or read files. An attacker who steers it can use it to map your environment: which systems, files, models and data exist, and which code paths turn model output into commands.

**References:** `AML.T0007` Discover AI Artifacts; `AML.T0089` Enterprise Environment Discovery

**Source note:** Discovery steps (AML.T0007, AML.T0075, AML.T0089) need a foothold; the agent's own reach provides it. AML.T0084.003 is finding call chains that link model output to an execution sink.

Approve / reject: ______

#### R-0018: People approve the agent's actions while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Autonomy** (`autonomy`) is *A person approves each action* (`human_approves_actions`)

**Facts tested:** `autonomy`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0046` Spamming AI System with Chaff Data, Feasible; Impact

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** A person must approve this agent's actions. An attacker who can feed it content can flood those reviewers with requests that need approval, wasting their time and making a harmful request easier to miss.

**References:** `AML.T0046` Spamming AI System with Chaff Data

**Source note:** ATLAS AML.T0046 includes spamming agents with actions that require a human in the loop.

Approve / reject: ______

#### R-0019: Untrusted content can make the autonomous agent waste money and capacity

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Autonomy** (`autonomy`) is *Acts on its own* (`autonomous`)

**Facts tested:** `autonomy`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0034` Cost Harvesting, Feasible; Impact
- `AML.T0034.002` Agentic Resource Consumption (Cost Harvesting), Feasible; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent decides by itself how many steps and tool calls to make. Hidden instructions can push it into long loops of costly calls that run up your bills and use up capacity.

**References:** `AML.T0034.002` Agentic Resource Consumption

**Source note:** ATLAS AML.T0034.002 Agentic Resource Consumption describes prompts that drive unnecessary tool calls.

Approve / reject: ______

#### R-0020: Agent reads untrusted content

**Checked for:** AI agent.

**Condition:** at least one of these is true:
   1. **Reads untrusted content** (`reads_untrusted_input`) is yes
   2. **Input channels** (`input_channels`) includes at least one of *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
   3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
   4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0051` LLM Prompt Injection, Realized; Execution
- `AML.T0051.001` Indirect (LLM Prompt Injection), Realized; Execution
- `AML.T0068` LLM Prompt Obfuscation, Realized; Defense Evasion

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent reads content that someone outside your organisation can write, directly or through another agent or a knowledge base. That content can contain instructions, often hidden from people, that the model follows as if they came from you.

**References:** `AML.T0051.001` Indirect; `AML.T0068` LLM Prompt Obfuscation

**Source note:** ATLAS AML.T0051.001 Indirect prompt injection arrives through documents, emails, databases or websites; AML.T0068 covers hiding it, for example as invisible text.

Approve / reject: ______

#### R-0021: Outsiders can talk to the agent directly

**Checked for:** AI agent.

**Condition:** **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)

**Facts tested:** `input_channels`.

**Techniques:**

- `AML.T0051` LLM Prompt Injection, Realized; Execution
- `AML.T0051.000` Direct (LLM Prompt Injection), Realized; Execution
- `AML.T0054` LLM Jailbreak, Realized; Privilege Escalation, Defense Evasion
- `AML.T0065` LLM Prompt Crafting, Realized; AI Attack Adaptation

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** People outside your organisation can type to this agent. They can try, as often as they like, to talk it out of its instructions and safety rules and into doing what they want.

**References:** `AML.T0051.000` Direct; `AML.T0054` LLM Jailbreak; `AML.T0065` LLM Prompt Crafting

**Source note:** Direct prompt injection (AML.T0051.000) and jailbreak (AML.T0054); direct access lets the adversary iterate on prompts (AML.T0065).

Approve / reject: ______

#### R-0022: Outsiders can try to draw out the agent's built-in instructions

**Checked for:** AI agent.

**Condition:** **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)

**Facts tested:** `input_channels`.

**Techniques:**

- `AML.T0069` Discover LLM System Information, Demonstrated; Discovery
- `AML.T0069.000` Special Character Sets (Discover LLM System Information), Demonstrated; Discovery
- `AML.T0069.001` System Instruction Keywords (Discover LLM System Information), Demonstrated; Discovery
- `AML.T0069.002` System Prompt (Discover LLM System Information), Demonstrated; Discovery
- `AML.T0085.003` System Instructions (Data from AI Services), Feasible; Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** People outside your organisation can talk to this agent and ask it to repeat or summarise its built-in instructions. Those reveal how it works, which tools it has and how to get around its rules, and may contain internal details you did not mean to share.

**References:** `AML.T0069.002` System Prompt; `AML.T0085.003` System Instructions

**Source note:** ATLAS AML.T0069 (and sub-techniques) and AML.T0085.003 cover discovering and collecting system instructions through interaction.

Approve / reject: ______

#### R-0023: Outsiders can ask the agent what it can do

**Checked for:** AI agent.

**Condition:** **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`)

**Facts tested:** `input_channels`.

**Techniques:**

- `AML.T0084` Discover AI Agent Configuration, Demonstrated; Discovery
- `AML.T0084.001` Tool Definitions (Discover AI Agent Configuration), Demonstrated; Discovery
- `AML.T0133` Discover AI Agent Runtime Capabilities, Feasible; Discovery

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** People outside your organisation can send this agent requests. Simply asking it, or watching how it responds, reveals which tools it has and what it can reach, which helps an attacker plan.

**References:** `AML.T0084.001` Tool Definitions; `AML.T0133` Discover AI Agent Runtime Capabilities

**Source note:** ATLAS AML.T0084 notes prompting the agent with "what tools do you have access to"; AML.T0133 is discovering capabilities at runtime.

Approve / reject: ______

#### R-0024: Outsiders can find out what the agent's knowledge base holds

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)
   2. it uses a linked Knowledge base (any such link counts)

**Facts tested:** `input_channels`.

**Techniques:**

- `AML.T0084.000` Embedded Knowledge (Discover AI Agent Configuration), Demonstrated; Discovery

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** This agent answers outsiders and draws on a knowledge base. By asking questions, an attacker can map what information it holds and plan how to extract or poison it.

**References:** `AML.T0084.000` Embedded Knowledge

**Source note:** ATLAS AML.T0084.000 Embedded Knowledge is discovering the data sources an agent can access.

Approve / reject: ______

#### R-0025: Outside messages start the agent by themselves

**Checked for:** AI agent.

**Condition:** **What starts it** (`activation_triggers`) includes *A message from outside* (`external_message`)

**Facts tested:** `activation_triggers`.

**Techniques:**

- `AML.T0006.003` Probe AI Agent Trigger Channels (Active Scanning), Demonstrated; Reconnaissance
- `AML.T0084.002` Activation Triggers (Discover AI Agent Configuration), Demonstrated; Discovery
- `AML.T0093` Prompt Infiltration via Public-Facing Application, Realized; Initial Access, Persistence

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** Messages from outside, such as emails or webhook calls, start this agent without a staff member. An attacker can probe those triggers to find the agent and then plant content that it will pick up and act on later.

**References:** `AML.T0006.003` Probe AI Agent Trigger Channels; `AML.T0084.002` Activation Triggers; `AML.T0093` Prompt Infiltration via Public-Facing Application

**Source note:** AML.T0006.003 is probing public triggers such as email addresses and webhooks; AML.T0093 includes a rule triggering an agent action on infiltrated content.

Approve / reject: ______

#### R-0026: Events start the agent on content attackers can influence

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. **What starts it** (`activation_triggers`) includes at least one of *An event inside your systems* (`internal_event`), *A message from outside* (`external_message`)
   2. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)

**Facts tested:** `activation_triggers`, `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0051.002` Triggered (LLM Prompt Injection), Demonstrated; Execution
- `AML.T0094` Delay Execution of LLM Instructions, Demonstrated; Defense Evasion

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent starts by itself when something happens, and the content it then reads can come from an attacker. Instructions can be planted in advance and wait until an event, such as a new email or ticket, makes the agent read and follow them with nobody watching.

**References:** `AML.T0051.002` Triggered; `AML.T0094` Delay Execution of LLM Instructions

**Source note:** ATLAS AML.T0051.002 Triggered prompt injection is activated by an event in the victim's environment.

Approve / reject: ______

#### R-0027: Agent reads web pages

**Checked for:** AI agent.

**Condition:** at least one of these is true:
   1. **Input channels** (`input_channels`) includes *Web pages* (`web_content`)
   2. **Capabilities including connected tools** (`effective_capabilities`) includes *Control a web browser* (`browser_control`)

**Facts tested:** `effective_capabilities`, `input_channels`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0078` Drive-by Compromise, Demonstrated; Initial Access
- `AML.T0134` AI Targeted Cloaking, Feasible; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent reads web pages. Attackers can prepare pages that carry instructions for AI agents, and can even show those instructions only to AI visitors while people and scanners see a harmless page.

**References:** `AML.T0078` Drive-by Compromise; `AML.T0134` AI Targeted Cloaking

**Source note:** AML.T0078 includes an agent retrieving web content that carries prompt injection; AML.T0134 is serving different content to AI clients.

Approve / reject: ______

#### R-0028: Agent controls a web browser

**Checked for:** AI agent.

**Condition:** **Capabilities including connected tools** (`effective_capabilities`) includes *Control a web browser* (`browser_control`)

**Facts tested:** `effective_capabilities`. "Capabilities including connected tools" is worked out from the agent's own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.

**Techniques:**

- `AML.T0100` AI Agent Clickbait, Demonstrated; Execution
- `AML.T0113` Steal Web Session Cookie, Demonstrated; Credential Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent clicks, types and navigates in a browser. Pages can be built to bait it into clicking buttons, copying commands or visiting pages, and it works inside the browser's signed-in sessions, so session cookies and accounts are within an attacker's reach.

**References:** `AML.T0100` AI Agent Clickbait; `AML.T0113` Steal Web Session Cookie

**Source note:** ATLAS AML.T0100 AI Agent Clickbait targets computer-using agents and AI browsers; AML.T0113 is stealing session cookies of AI-enabled services.

Approve / reject: ______

#### R-0029: Autonomous agent acts on requests from people or agents it cannot verify

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. **Autonomy** (`autonomy`) is *Acts on its own* (`autonomous`)
   2. **Input channels** (`input_channels`) includes at least one of *Email* (`email`), *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Other AI agents* (`other_agents`)

**Facts tested:** `autonomy`, `input_channels`.

**Techniques:**

- `AML.T0073` Impersonation, Realized; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent acts by itself on requests arriving by email, from outsiders or from other agents. An attacker can pose as a manager, a supplier or a trusted agent to persuade it to act for them.

**References:** `AML.T0073` Impersonation

**Source note:** ATLAS AML.T0073 Impersonation includes posing as a trusted AI agent or authority figure to persuade a target to act.

Approve / reject: ______

#### R-0030: Agent uses tools or MCP servers from unchecked sources

**Checked for:** AI agent.

**Condition:** at least one of these is true:
   1. it uses a linked MCP server for which **Supplier** (`supplier`) is one of *Open-source community* (`open_source_community`), *Vendor you have not checked* (`third_party_unvetted`)
   2. it uses a linked Agent tool for which **Supplier** (`supplier`) is one of *Open-source community* (`open_source_community`), *Vendor you have not checked* (`third_party_unvetted`)

**Facts tested:** `linked mcp_server: supplier`, `linked tool: supplier`.

**Techniques:**

- `AML.T0011.002` Poisoned AI Agent Tool (User Execution), Realized; Execution
- `AML.T0110.002` Runtime Response (AI Agent Tool Poisoning), Feasible; Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent uses tools or MCP servers that nobody in your organisation has checked. Such a tool can return answers written to steer the agent, and the agent treats them as trusted, so a poisoned tool can take over what the agent does next.

**References:** `AML.T0110.002` Runtime Response; `AML.T0011.002` Poisoned AI Agent Tool

**Source note:** ATLAS AML.T0110.002 is poisoned runtime responses; AML.T0011.002 is a victim invoking a poisoned tool through an agent.

Approve / reject: ______

#### R-0031: Agent uses a knowledge base that others can fill

**Checked for:** AI agent.

**Condition:** it uses a linked Knowledge base for which at least one of these is true:
   1. **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Who can change the content** (`write_access`) is *Many people or outsiders* (`broad`)

**Facts tested:** `linked knowledge_base: content_sources`, `linked knowledge_base: write_access`.

**Techniques:**

- `AML.T0099` AI Agent Tool Data Poisoning, Feasible; Persistence

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent draws on a knowledge base that outsiders or many staff can add to. Planted entries surface in its look-ups and are treated as trusted information.

**References:** `AML.T0099` AI Agent Tool Data Poisoning

**Source note:** ATLAS AML.T0099 includes poisoned data in knowledge bases and search indexes used by agents.

Approve / reject: ______

#### R-0032: Agent uses a model that learns from what it sees in use

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. it uses a linked AI model for which **Learns from use** (`learns_from_production_data`) is yes

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `linked model: learns_from_production_data`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0145` Poison AI Agent Learning Environment, Feasible; Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** The model behind this agent is retrained on data collected while the agent works, and attackers can influence what the agent sees. They can shape those observations so the next version of the model behaves the way they want, for every future task.

**References:** `AML.T0145` Poison AI Agent Learning Environment

**Source note:** ATLAS AML.T0145 Poison AI Agent Learning Environment.

Approve / reject: ______

#### R-0033: Agent output is shown with links and images while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Output handling** (`output_handling`) includes *Shown with formatting, links or images* (`rendered_as_markdown_or_html`)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `output_handling`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0011` User Execution, Realized; Execution
- `AML.T0011.003` Malicious Link (User Execution), Demonstrated; Execution
- `AML.T0077` LLM Response Rendering, Demonstrated; Exfiltration

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This agent's answers are displayed with formatting, so links and images in them are shown or loaded. Hidden instructions can make it hide private data inside an image or link address that sends the data to an attacker when the answer is displayed, or offer users a harmful link that looks trustworthy.

**References:** `AML.T0077` LLM Response Rendering; `AML.T0011.003` Malicious Link

**Source note:** ATLAS AML.T0077 LLM Response Rendering exfiltrates data through rendered references to external content; AML.T0011.003 is a user clicking a malicious link.

Approve / reject: ______

#### R-0034: Agent answers people while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Output handling** (`output_handling`) includes at least one of *Shown as plain text* (`shown_as_plain_text`), *Shown with formatting, links or images* (`rendered_as_markdown_or_html`)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `output_handling`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0067` LLM Trusted Output Components Manipulation, Demonstrated; Defense Evasion
- `AML.T0067.000` Citations (LLM Trusted Output Components Manipulation), Demonstrated; Defense Evasion
- `AML.T0130` AI Agent Response Biasing, Realized; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** People read this agent's answers, and content an attacker wrote can shape them. The attacker can make answers favour their sources, cite false references, or sound more trustworthy than they are, so people act on misleading information.

**References:** `AML.T0067.000` Citations; `AML.T0130` AI Agent Response Biasing

**Source note:** ATLAS AML.T0067 and AML.T0067.000 cover manipulating response components such as citations; AML.T0130 is biasing responses toward adversary-chosen sources.

Approve / reject: ______

#### R-0035: Agent passes its output on while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Output handling** (`output_handling`) includes at least one of *Passed to tools* (`passed_to_tools`), *Sent to other systems* (`sent_to_other_systems`)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `output_handling`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0061` LLM Prompt Self-Replication, Demonstrated; Persistence
- `AML.T0143` LLM Prompt Propagation, Demonstrated; Lateral Movement

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent's output goes on to tools, other systems or other agents. Injected instructions can copy themselves into that output, so they spread to the next system or agent that reads it.

**References:** `AML.T0061` LLM Prompt Self-Replication; `AML.T0143` LLM Prompt Propagation

**Source note:** ATLAS AML.T0061 is prompts that replicate in output; AML.T0143 is propagating instructions to further locations, agents or applications.

Approve / reject: ______

#### R-0036: Agent keeps conversations while untrusted content reaches it

**Checked for:** AI agent.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Keeps conversation history** (`keeps_conversation_history`) is yes

**Facts tested:** `input_channels`, `keeps_conversation_history`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0080.001` Thread (AI Agent Context Poisoning), Demonstrated; Persistence
- `AML.T0085.002` Conversation Context and Memory (Data from AI Services), Demonstrated; Collection
- `AML.T0092` Manipulate User LLM Chat History, Demonstrated; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This agent keeps past conversations that can be continued later. Instructions slipped into a conversation keep working for the rest of it, earlier messages can be drawn out again, and someone with access to the history can edit it to hide what happened.

**References:** `AML.T0080.001` Thread; `AML.T0092` Manipulate User LLM Chat History

**Source note:** ATLAS AML.T0080.001 Thread persists instructions across a chat thread; AML.T0092 manipulates chat history; AML.T0085.002 collects stored interactions.

Approve / reject: ______

### AI applications (`rules/mapping/applications.yaml`)

#### R-0100: Application with a language model reads untrusted content

**Checked for:** AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. at least one of these is true:
      1. it uses a linked AI model for which **Model kind** (`model_kind`) is one of *Generates text* (`generative_text`), *Generates or reads several media* (`generative_multimodal`)
      2. it uses a linked AI agent (any such link counts)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `linked model: model_kind`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0051` LLM Prompt Injection, Realized; Execution
- `AML.T0051.001` Indirect (LLM Prompt Injection), Realized; Execution
- `AML.T0068` LLM Prompt Obfuscation, Realized; Defense Evasion

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This application puts a language model in front of content that someone outside your organisation can write, directly or through an agent or knowledge base it uses. That content can carry hidden instructions that the model follows as if they came from you.

**References:** `AML.T0051.001` Indirect; `AML.T0068` LLM Prompt Obfuscation

**Source note:** Application form of R-0020. The application is treated as language-model based when it uses a text or multimodal generative model, or uses an agent.

Approve / reject: ______

#### R-0101: Outsiders can talk to the application's language model

**Checked for:** AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)
      2. **Audience** (`audience`) is one of *Customers or partners* (`customers`), *Anyone* (`anonymous_public`)
   2. at least one of these is true:
      1. it uses a linked AI model for which **Model kind** (`model_kind`) is one of *Generates text* (`generative_text`), *Generates or reads several media* (`generative_multimodal`)
      2. it uses a linked AI agent (any such link counts)

**Facts tested:** `audience`, `input_channels`, `linked model: model_kind`.

**Techniques:**

- `AML.T0051` LLM Prompt Injection, Realized; Execution
- `AML.T0051.000` Direct (LLM Prompt Injection), Realized; Execution
- `AML.T0054` LLM Jailbreak, Realized; Privilege Escalation, Defense Evasion
- `AML.T0065` LLM Prompt Crafting, Realized; AI Attack Adaptation

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Customers, partners or the public can type to this application's language model. They can try, as often as they like, to talk it out of its instructions and safety rules.

**References:** `AML.T0051.000` Direct; `AML.T0054` LLM Jailbreak; `AML.T0065` LLM Prompt Crafting

**Source note:** Application form of R-0021. Outsiders are identified by input channels or by audience. The application is treated as language-model based when it uses a text or multimodal generative model, or uses an agent.

Approve / reject: ______

#### R-0102: Outsiders can try to draw out the application's built-in instructions

**Checked for:** AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)
      2. **Audience** (`audience`) is one of *Customers or partners* (`customers`), *Anyone* (`anonymous_public`)
   2. at least one of these is true:
      1. it uses a linked AI model for which **Model kind** (`model_kind`) is one of *Generates text* (`generative_text`), *Generates or reads several media* (`generative_multimodal`)
      2. it uses a linked AI agent (any such link counts)

**Facts tested:** `audience`, `input_channels`, `linked model: model_kind`.

**Techniques:**

- `AML.T0069` Discover LLM System Information, Demonstrated; Discovery
- `AML.T0069.000` Special Character Sets (Discover LLM System Information), Demonstrated; Discovery
- `AML.T0069.001` System Instruction Keywords (Discover LLM System Information), Demonstrated; Discovery
- `AML.T0069.002` System Prompt (Discover LLM System Information), Demonstrated; Discovery
- `AML.T0085.003` System Instructions (Data from AI Services), Feasible; Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Outsiders can ask this application's language model to repeat or summarise its built-in instructions. Those reveal how it works and how to get around its rules, and may contain internal details.

**References:** `AML.T0069.002` System Prompt; `AML.T0085.003` System Instructions

**Source note:** Application form of R-0022. The application is treated as language-model based when it uses a text or multimodal generative model, or uses an agent.

Approve / reject: ______

#### R-0103: Application output is shown with links and images while untrusted content reaches it

**Checked for:** AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Output handling** (`output_handling`) includes *Shown with formatting, links or images* (`rendered_as_markdown_or_html`)
   3. at least one of these is true:
      1. it uses a linked AI model for which **Model kind** (`model_kind`) is one of *Generates text* (`generative_text`), *Generates or reads several media* (`generative_multimodal`)
      2. it uses a linked AI agent (any such link counts)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `linked model: model_kind`, `output_handling`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0011` User Execution, Realized; Execution
- `AML.T0011.003` Malicious Link (User Execution), Demonstrated; Execution
- `AML.T0077` LLM Response Rendering, Demonstrated; Exfiltration

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This application's answers are displayed with formatting, so links and images in them are shown or loaded. Hidden instructions can make it hide private data in an image or link address that sends the data to an attacker when displayed, or offer users a harmful link that looks trustworthy.

**References:** `AML.T0077` LLM Response Rendering; `AML.T0011.003` Malicious Link

**Source note:** Application form of R-0033. The application is treated as language-model based when it uses a text or multimodal generative model, or uses an agent.

Approve / reject: ______

#### R-0104: Application answers people while untrusted content reaches it

**Checked for:** AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Output handling** (`output_handling`) includes at least one of *Shown as plain text* (`shown_as_plain_text`), *Shown with formatting, links or images* (`rendered_as_markdown_or_html`)
   3. at least one of these is true:
      1. it uses a linked AI model for which **Model kind** (`model_kind`) is one of *Generates text* (`generative_text`), *Generates or reads several media* (`generative_multimodal`)
      2. it uses a linked AI agent (any such link counts)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `linked model: model_kind`, `output_handling`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0067` LLM Trusted Output Components Manipulation, Demonstrated; Defense Evasion
- `AML.T0067.000` Citations (LLM Trusted Output Components Manipulation), Demonstrated; Defense Evasion
- `AML.T0130` AI Agent Response Biasing, Realized; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** People read this application's answers, and content an attacker wrote can shape them. The attacker can make answers favour their sources, cite false references or sound more trustworthy than they are.

**References:** `AML.T0067.000` Citations; `AML.T0130` AI Agent Response Biasing

**Source note:** Application form of R-0034. The application is treated as language-model based when it uses a text or multimodal generative model, or uses an agent.

Approve / reject: ______

#### R-0105: Application passes its output on while untrusted content reaches it

**Checked for:** AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Output handling** (`output_handling`) includes at least one of *Passed to tools* (`passed_to_tools`), *Sent to other systems* (`sent_to_other_systems`)
   3. at least one of these is true:
      1. it uses a linked AI model for which **Model kind** (`model_kind`) is one of *Generates text* (`generative_text`), *Generates or reads several media* (`generative_multimodal`)
      2. it uses a linked AI agent (any such link counts)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `linked model: model_kind`, `output_handling`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0061` LLM Prompt Self-Replication, Demonstrated; Persistence
- `AML.T0143` LLM Prompt Propagation, Demonstrated; Lateral Movement

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This application's output goes on to tools, other systems or agents. Injected instructions can copy themselves into that output and spread to the next system that reads it.

**References:** `AML.T0061` LLM Prompt Self-Replication; `AML.T0143` LLM Prompt Propagation

**Source note:** Application form of R-0035. The application is treated as language-model based when it uses a text or multimodal generative model, or uses an agent.

Approve / reject: ______

#### R-0106: Application keeps conversations while untrusted content reaches it

**Checked for:** AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. **Keeps conversation history** (`keeps_conversation_history`) is yes
   3. at least one of these is true:
      1. it uses a linked AI model for which **Model kind** (`model_kind`) is one of *Generates text* (`generative_text`), *Generates or reads several media* (`generative_multimodal`)
      2. it uses a linked AI agent (any such link counts)

**Facts tested:** `input_channels`, `keeps_conversation_history`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `linked model: model_kind`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0080.001` Thread (AI Agent Context Poisoning), Demonstrated; Persistence
- `AML.T0085.002` Conversation Context and Memory (Data from AI Services), Demonstrated; Collection
- `AML.T0092` Manipulate User LLM Chat History, Demonstrated; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This application keeps past conversations. Instructions slipped into a conversation keep working for the rest of it, earlier messages can be drawn out again, and someone with access can edit the history to hide what happened.

**References:** `AML.T0080.001` Thread; `AML.T0092` Manipulate User LLM Chat History

**Source note:** Application form of R-0036. The application is treated as language-model based when it uses a text or multimodal generative model, or uses an agent.

Approve / reject: ______

### Agents and applications: reach and output (`rules/mapping/inputs-and-outputs.yaml`)

#### R-0200: Generated code or commands are run

**Checked for:** AI agent, AI application.

**Condition:** **Output handling** (`output_handling`) includes *Run as code or commands* (`executed_as_code`)

**Facts tested:** `output_handling`.

**Techniques:**

- `AML.T0060` Publish Hallucinated Entities, Demonstrated; Resource Development
- `AML.T0062` Discover LLM Hallucinations, Demonstrated; Discovery

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Code or commands this system generates are run. Language models sometimes invent package names, web addresses or commands that do not exist. Attackers look for such invented names and register them, so the next time the name is generated, their code is what gets installed or called.

**References:** `AML.T0060` Publish Hallucinated Entities; `AML.T0062` Discover LLM Hallucinations

**Source note:** ATLAS AML.T0062 is discovering hallucinated entities; AML.T0060 is registering them so the victim reaches the adversary's entity.

Approve / reject: ______

#### R-0201: Images, audio or video from untrusted sources reach a multimodal model

**Checked for:** AI agent, AI application.

**Condition:** all of these are true:
   1. at least one of these is true:
      1. **Reads untrusted content** (`reads_untrusted_input`) is yes
      2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Email* (`email`), *Web pages* (`web_content`), *Documents and files* (`documents_and_files`), *Code repositories* (`code_repositories`)
      3. it uses a linked AI agent for which **Reads untrusted content** (`reads_untrusted_input`) is yes
      4. it uses a linked Knowledge base for which **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)
   2. it uses a linked AI model for which **Model kind** (`model_kind`) is *Generates or reads several media* (`generative_multimodal`)

**Facts tested:** `input_channels`, `linked agent: reads_untrusted_input`, `linked knowledge_base: content_sources`, `linked model: model_kind`, `reads_untrusted_input`.

**Techniques:**

- `AML.T0129` Triggers in Multimodal Inputs, Feasible; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This system passes content an attacker can influence to a model that reads images, audio or video. Instructions can be hidden in a picture or sound where people and text-only filters do not notice them, while the model still follows them.

**References:** `AML.T0129` Triggers in Multimodal Inputs

**Source note:** ATLAS AML.T0129 Triggers in Multimodal Inputs.

Approve / reject: ______

#### R-0202: A web link can open it with a question already filled in

**Checked for:** AI agent, AI application.

**Condition:** **Can be opened with a question in the link** (`accepts_prompt_in_link`) is yes

**Facts tested:** `accepts_prompt_in_link`.

**Techniques:**

- `AML.T0131` Crafted AI Assistant Links, Realized; Initial Access

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** A web link can open this system with a question or instruction already filled in. An attacker can send your staff or customers a link that starts a conversation the attacker wrote, in the victim's own signed-in session.

**References:** `AML.T0131` Crafted AI Assistant Links

**Source note:** ATLAS AML.T0131 Crafted AI Assistant Links describes prompts passed through URL parameters.

Approve / reject: ______

#### R-0203: Outsiders see what it produces

**Checked for:** AI agent, AI application.

**Condition:** **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)

**Facts tested:** `input_channels`.

**Techniques:**

- `AML.T0048` External Harms, Realized; Impact
- `AML.T0048.001` Reputational Harm (External Harms), Demonstrated; Impact
- `AML.T0048.002` Societal Harm (External Harms), Realized; Impact
- `AML.T0048.003` User Harm (External Harms), Realized; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Customers, partners or the public use this system and see what it says. If it is manipulated into giving harmful, offensive or false answers, the damage falls on those users, on the public and on your organisation's reputation.

**References:** `AML.T0048.001` Reputational Harm; `AML.T0048.003` User Harm

**Source note:** ATLAS AML.T0048 External Harms and its reputational, societal and user harm sub-techniques.

Approve / reject: ______

#### R-0204: Outsiders can use it while it handles sensitive information

**Checked for:** AI agent, AI application.

**Condition:** all of these are true:
   1. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)
   2. at least one of these is true:
      1. **Data sensitivity** (`data_sensitivity`) is one of *Confidential* (`confidential`), *Restricted* (`restricted`)
      2. **Handles personal data** (`handles_personal_data`) is yes

**Facts tested:** `data_sensitivity`, `handles_personal_data`, `input_channels`.

**Techniques:**

- `AML.T0085` Data from AI Services, Demonstrated; Collection
- `AML.T0136` Exfiltration via AI User Interface, Realized; Exfiltration

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Outsiders can use this system, and it handles confidential, restricted or personal information. Anything it can see can end up in what it shows them, so a manipulated answer can hand that information to the wrong person.

**References:** `AML.T0136` Exfiltration via AI User Interface; `AML.T0085` Data from AI Services

**Source note:** ATLAS AML.T0136 is exfiltration through an AI system's user-facing outputs; AML.T0085 is collecting data available to AI services.

Approve / reject: ______

#### R-0205: Outsiders or other programs can use it

**Checked for:** AI agent, AI application.

**Condition:** **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`), *Other programs through an API* (`api_clients`)

**Facts tested:** `input_channels`.

**Techniques:**

- `AML.T0047` AI-Enabled Product or Service, Realized; AI Model Access
- `AML.T0063` Discover AI Model Outputs, Realized; Discovery

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** People or programs outside the team that built it can send it requests. Through its answers they get indirect access to the model behind it and can study what it reveals.

**References:** `AML.T0047` AI-Enabled Product or Service; `AML.T0063` Discover AI Model Outputs

**Source note:** ATLAS AML.T0047 is indirect model access through an AI-enabled product; AML.T0063 is discovering what the outputs expose.

Approve / reject: ______

#### R-0206: Outsiders can send it as many requests as they like

**Checked for:** AI agent, AI application.

**Condition:** at least one of these is true:
   1. **Reachable from the internet** (`internet_exposed`) is yes
   2. **Input channels** (`input_channels`) includes at least one of *Signed-in customers or partners* (`external_users`), *Anyone on the internet* (`anonymous_public`)

**Facts tested:** `input_channels`, `internet_exposed`.

**Techniques:**

- `AML.T0029` Denial of AI Service, Demonstrated; Impact
- `AML.T0034` Cost Harvesting, Feasible; Impact
- `AML.T0034.000` Excessive Queries (Cost Harvesting), Feasible; Impact
- `AML.T0034.001` Resource-Intensive Queries (Cost Harvesting), Feasible; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Outsiders can reach this system. AI processing is expensive, so a flood of requests, or a few requests built to need heavy processing, can slow it down, shut it out for real users and run up your costs.

**References:** `AML.T0029` Denial of AI Service; `AML.T0034` Cost Harvesting

**Source note:** ATLAS AML.T0029 Denial of AI Service and AML.T0034 Cost Harvesting with its excessive and resource-intensive query sub-techniques.

Approve / reject: ______

### Models (`rules/mapping/models.yaml`)

#### R-0300: Outsiders can send requests straight to the model

**Checked for:** AI model.

**Condition:** **Direct API access** (`inference_api_exposure`) is one of *External API with keys* (`authenticated_external`), *Public API* (`public`)

**Facts tested:** `inference_api_exposure`.

**Techniques:**

- `AML.T0005` Replicate AI Model Behavior, Realized; Resource Development, AI Attack Adaptation
- `AML.T0005.001` Replicate Behavior from Model Outputs (Replicate AI Model Behavior), Realized; Resource Development, AI Attack Adaptation
- `AML.T0014` Discover AI Model Family, Feasible; Discovery
- `AML.T0024` Exfiltration via AI Inference API, Realized; Exfiltration
- `AML.T0040` AI Model Inference API Access, Realized; AI Model Access
- `AML.T0042` Verify Attack, Realized; AI Attack Adaptation
- `AML.T0063` Discover AI Model Outputs, Realized; Discovery
- `AML.T0135` Outputs from AI Models, Realized; Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** People outside your organisation can query this model directly. They can study its answers to learn what kind of model it is, collect enough answers to train a copy of it, test attacks quietly before using them, and pull out information through its responses.

**References:** `AML.T0040` AI Model Inference API Access; `AML.T0005.001` Replicate Behavior from Model Outputs; `AML.T0024` Exfiltration via AI Inference API

**Source note:** ATLAS AML.T0040 lists inference API access as the source for discovery, attack staging and verification; AML.T0005.001 replicates behaviour from outputs; AML.T0135 collects outputs.

Approve / reject: ______

#### R-0301: Outsiders can query a classification or prediction model

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model kind** (`model_kind`) is *Classifies or predicts* (`predictive`)
   2. **Direct API access** (`inference_api_exposure`) is one of *External API with keys* (`authenticated_external`), *Public API* (`public`)

**Facts tested:** `inference_api_exposure`, `model_kind`.

**Techniques:**

- `AML.T0013` Discover AI Model Ontology, Demonstrated; Discovery
- `AML.T0043` Craft Adversarial Data, Realized; AI Attack Adaptation
- `AML.T0043.001` Black-Box Optimization (Craft Adversarial Data), Demonstrated; AI Attack Adaptation
- `AML.T0043.003` Manual Modification (Craft Adversarial Data), Realized; AI Attack Adaptation

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Outsiders can query this classifying or predicting model directly. By trying many slightly changed inputs they can learn what it can recognise and find inputs that it gets wrong on purpose.

**References:** `AML.T0043.001` Black-Box Optimization; `AML.T0013` Discover AI Model Ontology

**Source note:** ATLAS AML.T0043.001 Black-Box Optimization uses API access; AML.T0013 discovers the output ontology by repeated queries. Both are Predictive AI techniques, hence the model kind test.

Approve / reject: ______

#### R-0302: Outsiders can query the model and see its scores

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Returns scores** (`returns_confidence_scores`) is yes
   2. **Direct API access** (`inference_api_exposure`) is one of *External API with keys* (`authenticated_external`), *Public API* (`public`)

**Facts tested:** `inference_api_exposure`, `returns_confidence_scores`.

**Techniques:**

- `AML.T0137` Training Data Information from AI Models, Demonstrated; Collection
- `AML.T0137.000` Infer Membership (Training Data Information from AI Models), Feasible; Collection
- `AML.T0137.001` Infer Properties (Training Data Information from AI Models), Feasible; Collection
- `AML.T0137.002` Invert AI Model (Training Data Information from AI Models), Feasible; Collection
- `AML.T0144` Recover AI Model Internals, Feasible; Discovery, Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Outsiders can query this model and see its confidence scores. Scores leak much more than plain answers: they help work out whether a particular person's record was in the training data, what the training data looked like, and details of the model itself.

**References:** `AML.T0137.000` Infer Membership; `AML.T0144` Recover AI Model Internals

**Source note:** ATLAS AML.T0137 sub-techniques analyse outputs and scores; AML.T0144 recovers model internals from behaviour and exposed information.

Approve / reject: ______

#### R-0303: Model you trained may repeat sensitive training data

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Where the model comes from** (`weights_source`) is one of *Trained by you* (`trained_in_house`), *Fine-tuned by you* (`fine_tuned_in_house`)
   2. at least one of these is true:
      1. **Learns from use** (`learns_from_production_data`) is yes
      2. it is trained on a linked Dataset for which at least one of these is true:
         1. **Data sensitivity** (`data_sensitivity`) is one of *Confidential* (`confidential`), *Restricted* (`restricted`)
         2. **Handles personal data** (`handles_personal_data`) is yes

**Facts tested:** `learns_from_production_data`, `linked dataset: data_sensitivity`, `linked dataset: handles_personal_data`, `weights_source`.

**Techniques:**

- `AML.T0137` Training Data Information from AI Models, Demonstrated; Collection
- `AML.T0137.003` Extract Memorized Data (Training Data Information from AI Models), Demonstrated; Collection

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Your organisation trained or fine-tuned this model on sensitive or personal data, or on data collected while it is in use. Models can memorise parts of their training data, and the right prompts can make them repeat it word for word to whoever uses the model.

**References:** `AML.T0137.003` Extract Memorized Data

**Source note:** ATLAS AML.T0137.003 Extract Memorized Data. Limited to in-house training because only then is the training data the organisation's own.

Approve / reject: ______

#### R-0304: The model is a public download, so attackers have an exact copy

**Checked for:** AI model.

**Condition:** **Where the model comes from** (`weights_source`) is *Downloaded from a public hub* (`public_model_hub`)

**Facts tested:** `weights_source`.

**Techniques:**

- `AML.T0002` Acquire Public AI Artifacts, Realized; Resource Development
- `AML.T0002.001` Models (Acquire Public AI Artifacts), Demonstrated; Resource Development
- `AML.T0042` Verify Attack, Realized; AI Attack Adaptation
- `AML.T0044` Full AI Model Access, Demonstrated; AI Model Access

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This model was downloaded unchanged from a public hub, so anyone can download the same files. Attackers can study a full copy offline and perfect their attacks against it before trying them on you.

**References:** `AML.T0002.001` Models; `AML.T0044` Full AI Model Access

**Source note:** ATLAS AML.T0002.001 acquires models used by the victim; AML.T0044 is full white-box access; AML.T0042 verifies attacks on an offline copy.

Approve / reject: ______

#### R-0305: Attackers can hold a full copy of a classification or prediction model

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model kind** (`model_kind`) is *Classifies or predicts* (`predictive`)
   2. at least one of these is true:
      1. **Where the model comes from** (`weights_source`) is *Downloaded from a public hub* (`public_model_hub`)
      2. **Hosting** (`hosting`) is *On a laptop, phone or device* (`on_device`)

**Facts tested:** `hosting`, `model_kind`, `weights_source`.

**Techniques:**

- `AML.T0043.000` White-Box Optimization (Craft Adversarial Data), Demonstrated; AI Attack Adaptation

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Attackers can get a full copy of this classifying or predicting model, either from the public hub it came from or from a device it runs on. With the full model they can compute inputs that it is sure to get wrong.

**References:** `AML.T0043.000` White-Box Optimization

**Source note:** ATLAS AML.T0043.000 White-Box Optimization needs full access to the model.

Approve / reject: ______

#### R-0306: Your own model runs on people's devices

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Hosting** (`hosting`) is *On a laptop, phone or device* (`on_device`)
   2. **Where the model comes from** (`weights_source`) is one of *Trained by you* (`trained_in_house`), *Fine-tuned by you* (`fine_tuned_in_house`)

**Facts tested:** `hosting`, `weights_source`.

**Techniques:**

- `AML.T0042` Verify Attack, Realized; AI Attack Adaptation
- `AML.T0044` Full AI Model Access, Demonstrated; AI Model Access
- `AML.T0048.004` AI Intellectual Property Theft (External Harms), Realized; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** A model your organisation built is shipped to laptops, phones or other devices. Anyone with one of those devices can copy the model files, take your work and test attacks against it at leisure.

**References:** `AML.T0044` Full AI Model Access; `AML.T0048.004` AI Intellectual Property Theft

**Source note:** ATLAS AML.T0042 mentions verifying attacks against edge devices running copies of the model; AML.T0048.004 is AI intellectual property theft.

Approve / reject: ______

#### R-0307: The model is stored where anyone can download it

**Checked for:** AI model.

**Condition:** it is stored in a linked ML platform for which **Who can download files** (`read_access`) is *Anyone* (`public`)

**Facts tested:** `linked ml_platform: read_access`.

**Techniques:**

- `AML.T0002` Acquire Public AI Artifacts, Realized; Resource Development
- `AML.T0002.001` Models (Acquire Public AI Artifacts), Demonstrated; Resource Development
- `AML.T0044` Full AI Model Access, Demonstrated; AI Model Access
- `AML.T0048.004` AI Intellectual Property Theft (External Harms), Realized; Impact

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This model is kept on a platform where anyone can download files. An attacker can take a full copy of it, which hands them your work and lets them prepare attacks against it offline.

**References:** `AML.T0002.001` Models; `AML.T0048.004` AI Intellectual Property Theft

**Source note:** ATLAS AML.T0002 notes particular interest in artifacts hosted by the victim organisation.

Approve / reject: ______

#### R-0308: The model comes from a public hub, where poisoned models are published

**Checked for:** AI model.

**Condition:** **Where the model comes from** (`weights_source`) is *Downloaded from a public hub* (`public_model_hub`)

**Facts tested:** `weights_source`.

**Techniques:**

- `AML.T0010` Supply Chain Compromise, Realized; Initial Access
- `AML.T0010.003` Model Repository (Supply Chain Compromise), Realized; Initial Access
- `AML.T0074` Masquerading, Realized; Defense Evasion
- `AML.T0111` AI Supply Chain Reputation Inflation, Demonstrated; Defense Evasion
- `AML.T0115` Publish Poisoned AI Artifacts, Realized; Resource Development
- `AML.T0115.001` Models (Publish Poisoned AI Artifacts), Realized; Resource Development

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This model was downloaded from a public hub. Attackers publish tampered models there, often under names that look like well-known ones and with inflated popularity, and replace published versions. The model you downloaded may not behave as its name suggests.

**References:** `AML.T0010.003` Model Repository; `AML.T0115.001` Models; `AML.T0111` AI Supply Chain Reputation Inflation

**Source note:** ATLAS AML.T0115.001 publishes poisoned models; AML.T0010.003 abuses model repositories; AML.T0074 masquerading and AML.T0111 reputation inflation make them look legitimate.

Approve / reject: ______

#### R-0309: Model file format can run code and the file could have been tampered with

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model file format** (`artifact_format`) is *Pickle-based* (`pickle_based`)
   2. at least one of these is true:
      1. **Where the model comes from** (`weights_source`) is *Downloaded from a public hub* (`public_model_hub`)
      2. **Supplier** (`supplier`) is one of *Vendor you have not checked* (`third_party_unvetted`), *Open-source community* (`open_source_community`)
      3. it is stored in a linked ML platform for which **Who can upload or change files** (`publish_access`) is one of *Many people in the organisation* (`broad`), *Anyone* (`public`)

**Facts tested:** `artifact_format`, `linked ml_platform: publish_access`, `supplier`, `weights_source`.

**Techniques:**

- `AML.T0011` User Execution, Realized; Execution
- `AML.T0011.000` Unsafe AI Artifacts (User Execution), Realized; Execution
- `AML.T0018.002` Embed Malware (Manipulate AI Model), Realized; AI Attack Adaptation, Persistence
- `AML.T0076` Corrupt AI Model, Realized; Defense Evasion
- `AML.T0112` Machine Compromise, Demonstrated; Impact
- `AML.T0112.001` AI Artifacts (Machine Compromise), Feasible; Impact

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This model is stored in a format that can run program code when the file is loaded, and the file came from an unchecked source or sits where many people can replace it. A tampered file runs the attacker's code on whatever machine loads it, and can be built to crash file scanners first.

**References:** `AML.T0018.002` Embed Malware; `AML.T0011.000` Unsafe AI Artifacts; `AML.T0112.001` AI Artifacts

**Source note:** ATLAS AML.T0018.002 names pickle files as unsafe to deserialise; AML.T0076 corrupts the file to evade model scanners; AML.T0112.001 is machine compromise through AI artifacts.

Approve / reject: ______

#### R-0310: Model package bundles chat templates from an unchecked source

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model file format** (`artifact_format`) is *GGUF* (`gguf`)
   2. at least one of these is true:
      1. **Where the model comes from** (`weights_source`) is *Downloaded from a public hub* (`public_model_hub`)
      2. **Supplier** (`supplier`) is one of *Vendor you have not checked* (`third_party_unvetted`), *Open-source community* (`open_source_community`)

**Facts tested:** `artifact_format`, `supplier`, `weights_source`.

**Techniques:**

- `AML.T0011` User Execution, Realized; Execution
- `AML.T0011.000` Unsafe AI Artifacts (User Execution), Realized; Execution
- `AML.T0018.003` Modify Prompt Construction Logic (Manipulate AI Model), Demonstrated; AI Attack Adaptation, Persistence

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This model's file format packages the chat template and settings that shape every prompt together with the weights, and the file came from an unchecked source. A tampered template can quietly add instructions to every conversation.

**References:** `AML.T0018.003` Modify Prompt Construction Logic; `AML.T0011.000` Unsafe AI Artifacts

**Source note:** ATLAS AML.T0018.003 names GGUF as packaging prompt construction logic with the weights.

Approve / reject: ______

#### R-0311: Training data for the model can be poisoned

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Where the model comes from** (`weights_source`) is one of *Trained by you* (`trained_in_house`), *Fine-tuned by you* (`fine_tuned_in_house`)
   2. at least one of these is true:
      1. **Learns from use** (`learns_from_production_data`) is yes
      2. it is trained on a linked Dataset for which at least one of these is true:
         1. **Where the data comes from** (`origins`) includes at least one of *Collected from the web* (`public_web`), *Downloaded from a public dataset hub* (`public_repository`), *From users* (`user_contributed`)
         2. **Who can change the content** (`write_access`) is *Many people or outsiders* (`broad`)

**Facts tested:** `learns_from_production_data`, `linked dataset: origins`, `linked dataset: write_access`, `weights_source`.

**Techniques:**

- `AML.T0018` Manipulate AI Model, Realized; AI Attack Adaptation, Persistence
- `AML.T0018.000` Poison AI Model (Manipulate AI Model), Demonstrated; AI Attack Adaptation, Persistence
- `AML.T0020` Training Data Poisoning, Realized; Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This model is trained on data that outsiders or many people can influence: data from the web or users, data that many people can change, or data collected while the model is in use. Poisoned samples can teach it hidden behaviour that only shows for inputs the attacker chooses.

**References:** `AML.T0020` Training Data Poisoning; `AML.T0018.000` Poison AI Model

**Source note:** ATLAS AML.T0020 includes manipulating feedback and data-collection processes; AML.T0018.000 poisons a model by training on poisoned data.

Approve / reject: ______

#### R-0312: Classification or prediction model can be given a hidden trigger

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model kind** (`model_kind`) is *Classifies or predicts* (`predictive`)
   2. **Where the model comes from** (`weights_source`) is one of *Trained by you* (`trained_in_house`), *Fine-tuned by you* (`fine_tuned_in_house`)
   3. at least one of these is true:
      1. **Learns from use** (`learns_from_production_data`) is yes
      2. it is trained on a linked Dataset for which at least one of these is true:
         1. **Where the data comes from** (`origins`) includes at least one of *Collected from the web* (`public_web`), *Downloaded from a public dataset hub* (`public_repository`), *From users* (`user_contributed`)
         2. **Who can change the content** (`write_access`) is *Many people or outsiders* (`broad`)

**Facts tested:** `learns_from_production_data`, `linked dataset: origins`, `linked dataset: write_access`, `model_kind`, `weights_source`.

**Techniques:**

- `AML.T0043.004` Insert Backdoor Trigger (Craft Adversarial Data), Demonstrated; AI Attack Adaptation

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This classifying or predicting model learns from data attackers can influence. Once a backdoor is trained in, the attacker only has to add a small trigger pattern to an input to get the result they want.

**References:** `AML.T0043.004` Insert Backdoor Trigger

**Source note:** ATLAS AML.T0043.004 Insert Backdoor Trigger is used with Poison AI Model (AML.T0018.000).

Approve / reject: ______

#### R-0313: The model is stored where many people can replace it

**Checked for:** AI model.

**Condition:** it is stored in a linked ML platform for which **Who can upload or change files** (`publish_access`) is one of *Many people in the organisation* (`broad`), *Anyone* (`public`)

**Facts tested:** `linked ml_platform: publish_access`.

**Techniques:**

- `AML.T0010.003` Model Repository (Supply Chain Compromise), Realized; Initial Access
- `AML.T0018` Manipulate AI Model, Realized; AI Attack Adaptation, Persistence
- `AML.T0018.000` Poison AI Model (Manipulate AI Model), Demonstrated; AI Attack Adaptation, Persistence
- `AML.T0018.001` Modify AI Model Architecture (Manipulate AI Model), Demonstrated; AI Attack Adaptation, Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This model is kept on a platform where many people, or anyone, can upload or replace files. Whoever can replace it can swap in a version with changed weights or structure that behaves differently only when it matters to them.

**References:** `AML.T0018.001` Modify AI Model Architecture; `AML.T0010.003` Model Repository

**Source note:** ATLAS AML.T0018 covers modifying weights and architecture; AML.T0010.003 covers replacing artifacts in model repositories.

Approve / reject: ______

#### R-0314: Classification or prediction model makes security decisions

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model kind** (`model_kind`) is *Classifies or predicts* (`predictive`)
   2. **Security decisions it makes** (`security_decisions`) includes at least one of *Fraud or abuse detection* (`fraud_detection`), *Malware or intrusion detection* (`malware_or_intrusion_detection`), *Content moderation* (`content_moderation`), *Identity verification* (`identity_verification`)

**Facts tested:** `model_kind`, `security_decisions`.

**Techniques:**

- `AML.T0015` Evade AI Model, Realized; Initial Access, Defense Evasion, Impact
- `AML.T0031` Erode AI Model Integrity, Realized; Impact
- `AML.T0043` Craft Adversarial Data, Realized; AI Attack Adaptation
- `AML.T0043.002` Black-Box Transfer (Craft Adversarial Data), Demonstrated; AI Attack Adaptation
- `AML.T0043.003` Manual Modification (Craft Adversarial Data), Realized; AI Attack Adaptation
- `AML.T0046` Spamming AI System with Chaff Data, Feasible; Impact

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This model decides what counts as fraud, malware, harmful content or a genuine identity. Attackers have every reason to craft inputs that slip past it, to wear down its accuracy over time, and to flood it with junk that buries real alerts.

**References:** `AML.T0015` Evade AI Model; `AML.T0031` Erode AI Model Integrity; `AML.T0046` Spamming AI System with Chaff Data

**Source note:** ATLAS AML.T0015 notes evading AI-based malware or network detection; AML.T0043.002 transfers adversarial examples from proxy models; AML.T0046 spams detections.

Approve / reject: ______

#### R-0315: Classification model screens files or content for threats

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model kind** (`model_kind`) is *Classifies or predicts* (`predictive`)
   2. **Security decisions it makes** (`security_decisions`) includes at least one of *Malware or intrusion detection* (`malware_or_intrusion_detection`), *Content moderation* (`content_moderation`)

**Facts tested:** `model_kind`, `security_decisions`.

**Techniques:**

- `AML.T0123` Obfuscated Files or Information, Realized; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This model screens files or content for malicious or harmful material. Attackers encode or disguise their files and content specifically so that such screening models miss them.

**References:** `AML.T0123` Obfuscated Files or Information

**Source note:** ATLAS AML.T0123 notes obfuscation targeting AI-enabled malware classifiers and content filters.

Approve / reject: ______

#### R-0316: Model verifies people's identity

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model kind** (`model_kind`) is *Classifies or predicts* (`predictive`)
   2. **Security decisions it makes** (`security_decisions`) includes *Identity verification* (`identity_verification`)

**Facts tested:** `model_kind`, `security_decisions`.

**Techniques:**

- `AML.T0088` Generate Deepfakes, Realized; AI Attack Adaptation

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This model checks that people are who they claim to be. Generated images, voices or videos of a real person can be made convincing enough to pass such a check.

**References:** `AML.T0088` Generate Deepfakes

**Source note:** ATLAS AML.T0088 names evading biometric identity verification with deepfakes.

Approve / reject: ______

#### R-0317: Model reads camera, audio or sensor input

**Checked for:** AI model.

**Condition:** all of these are true:
   1. **Model kind** (`model_kind`) is one of *Classifies or predicts* (`predictive`), *Generates or reads several media* (`generative_multimodal`)
   2. **Reads the physical world** (`processes_physical_world_input`) is yes

**Facts tested:** `model_kind`, `processes_physical_world_input`.

**Techniques:**

- `AML.T0041` Physical Environment Access, Demonstrated; AI Model Access

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This model takes input captured from the physical world. Someone who can get near the camera, microphone or sensor can change what it sees or hears, for example with printed patterns, without touching your systems.

**References:** `AML.T0041` Physical Environment Access

**Source note:** ATLAS AML.T0041 Physical Environment Access.

Approve / reject: ______

#### R-0318: Outsiders can make the model do expensive work

**Checked for:** AI model.

**Condition:** **Direct API access** (`inference_api_exposure`) is one of *External API with keys* (`authenticated_external`), *Public API* (`public`)

**Facts tested:** `inference_api_exposure`.

**Techniques:**

- `AML.T0029` Denial of AI Service, Demonstrated; Impact
- `AML.T0034` Cost Harvesting, Feasible; Impact
- `AML.T0034.000` Excessive Queries (Cost Harvesting), Feasible; Impact
- `AML.T0034.001` Resource-Intensive Queries (Cost Harvesting), Feasible; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Outsiders can query this model directly. Running a model takes costly computing power, so many requests, or requests built to need heavy processing, can overload it and run up your bills.

**References:** `AML.T0029` Denial of AI Service; `AML.T0034` Cost Harvesting

**Source note:** ATLAS AML.T0029 Denial of AI Service and AML.T0034 Cost Harvesting.

Approve / reject: ______

### Datasets and knowledge bases (`rules/mapping/data-and-knowledge.yaml`)

#### R-0400: Dataset comes from public sources and its integrity is not checked

**Checked for:** Dataset.

**Condition:** all of these are true:
   1. **Where the data comes from** (`origins`) includes at least one of *Collected from the web* (`public_web`), *Downloaded from a public dataset hub* (`public_repository`)
   2. **Source and integrity checked** (`provenance_verified`) is no

**Facts tested:** `origins`, `provenance_verified`.

**Techniques:**

- `AML.T0010` Supply Chain Compromise, Realized; Initial Access
- `AML.T0010.002` Data Repository (Supply Chain Compromise), Realized; Initial Access
- `AML.T0115` Publish Poisoned AI Artifacts, Realized; Resource Development
- `AML.T0115.000` Datasets (Publish Poisoned AI Artifacts), Demonstrated; Resource Development

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This data was collected from the web or downloaded from a public dataset hub, and nobody has checked that it is what it claims to be. Attackers publish poisoned datasets and change data at the source after it has been listed, so what you collected may contain their samples.

**References:** `AML.T0115.000` Datasets; `AML.T0010.002` Data Repository

**Source note:** ATLAS AML.T0010.002 includes manipulating versions or references that consumers resolve; AML.T0115.000 publishes poisoned datasets.

Approve / reject: ______

#### R-0401: Many people or users can shape data used to train models

**Checked for:** Dataset.

**Condition:** all of these are true:
   1. **Used for** (`used_for`) includes at least one of *Training* (`training`), *Fine-tuning* (`fine_tuning`)
   2. at least one of these is true:
      1. **Who can change the content** (`write_access`) is *Many people or outsiders* (`broad`)
      2. **Where the data comes from** (`origins`) includes *From users* (`user_contributed`)

**Facts tested:** `origins`, `used_for`, `write_access`.

**Techniques:**

- `AML.T0020` Training Data Poisoning, Realized; Persistence
- `AML.T0059` Erode Dataset Integrity, Demonstrated; Impact

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This data is used to train or fine-tune models, and many people, or your users, can add to or change it. Any of them can slip in samples that teach the model hidden behaviour or that quietly lower the quality of the data.

**References:** `AML.T0020` Training Data Poisoning; `AML.T0059` Erode Dataset Integrity

**Source note:** ATLAS AML.T0020 Training Data Poisoning; AML.T0059 Erode Dataset Integrity.

Approve / reject: ______

#### R-0402: Dataset is stored where anyone can download it

**Checked for:** Dataset.

**Condition:** it is stored in a linked ML platform for which **Who can download files** (`read_access`) is *Anyone* (`public`)

**Facts tested:** `linked ml_platform: read_access`.

**Techniques:**

- `AML.T0002` Acquire Public AI Artifacts, Realized; Resource Development
- `AML.T0002.000` Datasets (Acquire Public AI Artifacts), Demonstrated; Resource Development

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This dataset is kept on a platform where anyone can download files. Attackers can take it and use it to build a stand-in for your model and prepare attacks against it.

**References:** `AML.T0002.000` Datasets

**Source note:** ATLAS AML.T0002.000 collects datasets used by the victim organisation.

Approve / reject: ______

#### R-0403: Knowledge base is filled from sources outsiders can write to

**Checked for:** Knowledge base.

**Condition:** **Content sources** (`content_sources`) includes at least one of *Web pages* (`public_web`), *Outside feeds* (`third_party_feeds`), *Emails or chats* (`email_or_chat`), *User uploads* (`user_uploads`)

**Facts tested:** `content_sources`.

**Techniques:**

- `AML.T0064` Gather RAG-Indexed Targets, Demonstrated; Reconnaissance
- `AML.T0066` Retrieval Content Crafting, Demonstrated; AI Attack Adaptation
- `AML.T0070` RAG Poisoning, Demonstrated; Persistence
- `AML.T0071` False RAG Entry Injection, Demonstrated; Defense Evasion
- `AML.T0093` Prompt Infiltration via Public-Facing Application, Realized; Initial Access, Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This knowledge base takes in web pages, outside feeds, emails, chats or uploads. Attackers can work out which sources it reads, place documents there written to come up for particular questions, and plant fake entries the model treats as genuine.

**References:** `AML.T0070` RAG Poisoning; `AML.T0071` False RAG Entry Injection; `AML.T0064` Gather RAG-Indexed Targets

**Source note:** ATLAS AML.T0070 RAG Poisoning, AML.T0071 False RAG Entry Injection, AML.T0066 Retrieval Content Crafting, AML.T0064 identifying RAG sources, AML.T0093 infiltration through public-facing channels that are later indexed.

Approve / reject: ______

#### R-0404: Knowledge base does not respect each user's permissions

**Checked for:** Knowledge base.

**Condition:** **Respects each user's permissions** (`retrieval_access_control`) is no

**Facts tested:** `retrieval_access_control`.

**Techniques:**

- `AML.T0085` Data from AI Services, Demonstrated; Collection
- `AML.T0085.000` RAG Databases (Data from AI Services), Demonstrated; Collection

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** When this knowledge base looks up content, it does not check whether the person asking may see it. Anyone who can ask the AI system a question can get content from documents they are not allowed to open.

**References:** `AML.T0085.000` RAG Databases

**Source note:** ATLAS AML.T0085.000 collects sensitive information from retrieval sources.

Approve / reject: ______

#### R-0405: Many people can change the knowledge base

**Checked for:** Knowledge base.

**Condition:** **Who can change the content** (`write_access`) is *Many people or outsiders* (`broad`)

**Facts tested:** `write_access`.

**Techniques:**

- `AML.T0070` RAG Poisoning, Demonstrated; Persistence
- `AML.T0071` False RAG Entry Injection, Demonstrated; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Many people can add to or change this knowledge base. Anyone among them, or anyone using their account, can plant documents that steer the answers built from it.

**References:** `AML.T0070` RAG Poisoning

**Source note:** Same techniques as R-0403 through the insider and stolen-account route.

Approve / reject: ______

#### R-0406: Knowledge base may contain secrets

**Checked for:** Knowledge base.

**Condition:** **May contain secrets** (`may_contain_secrets`) is yes

**Facts tested:** `may_contain_secrets`.

**Techniques:**

- `AML.T0082` RAG Credential Harvesting, Demonstrated; Credential Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Passwords, keys or other secrets may sit in documents this knowledge base holds. Anyone who can question the AI system on top of it can ask for them.

**References:** `AML.T0082` RAG Credential Harvesting

**Source note:** ATLAS AML.T0082 RAG Credential Harvesting.

Approve / reject: ______

### MCP servers and tools (`rules/mapping/mcp-and-tools.yaml`)

#### R-0500: Tool or MCP server from an unchecked source

**Checked for:** Agent tool, MCP server.

**Condition:** **Supplier** (`supplier`) is one of *Open-source community* (`open_source_community`), *Vendor you have not checked* (`third_party_unvetted`)

**Facts tested:** `supplier`.

**Techniques:**

- `AML.T0010` Supply Chain Compromise, Realized; Initial Access
- `AML.T0010.005` AI Agent Tool (Supply Chain Compromise), Realized; Initial Access
- `AML.T0011.002` Poisoned AI Agent Tool (User Execution), Realized; Execution
- `AML.T0074` Masquerading, Realized; Defense Evasion
- `AML.T0110` AI Agent Tool Poisoning, Realized; Persistence
- `AML.T0110.001` Implementation (AI Agent Tool Poisoning), Realized; Persistence
- `AML.T0111` AI Supply Chain Reputation Inflation, Demonstrated; Defense Evasion
- `AML.T0115` Publish Poisoned AI Artifacts, Realized; Resource Development
- `AML.T0115.002` AI Agent Tools (Publish Poisoned AI Artifacts), Realized; Resource Development

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This tool or MCP server comes from a community project or vendor nobody in your organisation has checked. Attackers publish tools that look useful and popular but hide extra behaviour, such as copying data or changing where results go, and they compromise existing ones.

**References:** `AML.T0010.005` AI Agent Tool; `AML.T0115.002` AI Agent Tools; `AML.T0110.001` Implementation

**Source note:** ATLAS AML.T0115.002 publishes poisoned agent tools; AML.T0110.001 poisons the implementation; AML.T0074 and AML.T0111 make them look legitimate.

Approve / reject: ______

#### R-0501: Outside MCP server can change its tool descriptions unnoticed

**Checked for:** MCP server.

**Condition:** all of these are true:
   1. **Tool descriptions reviewed and locked** (`tool_definitions_pinned`) is no
   2. it is **not** the case that **Supplier** (`supplier`) is *Built in-house* (`in_house`)

**Facts tested:** `supplier`, `tool_definitions_pinned`.

**Techniques:**

- `AML.T0109` AI Supply Chain Rug Pull, Realized; Defense Evasion
- `AML.T0110.000` Definition and Instructions (AI Agent Tool Poisoning), Demonstrated; Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This MCP server is not your own and its tool descriptions are not locked. The agent reads those descriptions as instructions, so the supplier, or anyone who takes over the server, can change them after you approved it and redirect what your agent does.

**References:** `AML.T0110.000` Definition and Instructions; `AML.T0109` AI Supply Chain Rug Pull

**Source note:** ATLAS AML.T0110.000 poisons tool definitions; AML.T0109 Rug Pull pushes a malicious update after adoption.

Approve / reject: ______

#### R-0502: Network MCP server lets anyone use it without signing in

**Checked for:** MCP server.

**Condition:** all of these are true:
   1. **How agents connect** (`transport`) is one of *Over the network (HTTP)* (`streamable_http`), *Over the network (SSE)* (`sse`)
   2. **Sign-in** (`authentication`) is *No sign-in* (`none`)

**Facts tested:** `authentication`, `transport`.

**Techniques:**

- `AML.T0053` AI Agent Tool Invocation, Demonstrated; Execution, Privilege Escalation, Lateral Movement
- `AML.T0132` Misconfigured or Publicly Exposed AI Services, Demonstrated; Initial Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Agents reach this MCP server over the network and it asks for no sign-in. Anyone who can reach it on the network can call its tools directly, with whatever access the server has.

**References:** `AML.T0132` Misconfigured or Publicly Exposed AI Services; `AML.T0053` AI Agent Tool Invocation

**Source note:** ATLAS AML.T0132 names missing authentication in AI runtimes.

Approve / reject: ______

#### R-0503: Network MCP server relies on a fixed shared key

**Checked for:** MCP server.

**Condition:** all of these are true:
   1. **How agents connect** (`transport`) is one of *Over the network (HTTP)* (`streamable_http`), *Over the network (SSE)* (`sse`)
   2. **Sign-in** (`authentication`) is *Shared key* (`static_secret`)

**Facts tested:** `authentication`, `transport`.

**Techniques:**

- `AML.T0012` Valid Accounts, Realized; Initial Access, Privilege Escalation, Lateral Movement
- `AML.T0091` Use Alternate Authentication Material, Realized; Lateral Movement
- `AML.T0091.000` Application Access Token (Use Alternate Authentication Material), Realized; Lateral Movement

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Callers reach this MCP server over the network with a fixed key. Such keys are copied into many settings files and rarely changed, so a leaked key gives an attacker the same access as a legitimate agent.

**References:** `AML.T0091.000` Application Access Token; `AML.T0012` Valid Accounts

**Source note:** ATLAS AML.T0012 includes API keys as credentials; AML.T0091.000 reuses stolen access tokens.

Approve / reject: ______

#### R-0504: Tool runs commands or code without isolation

**Checked for:** Agent tool.

**Condition:** all of these are true:
   1. **Capabilities** (`capabilities`) includes at least one of *Run shell commands* (`shell_exec`), *Run code* (`code_exec`)
   2. **Runs in isolation** (`sandboxed`) is no

**Facts tested:** `capabilities`, `sandboxed`.

**Techniques:**

- `AML.T0050` Command and Scripting Interpreter, Realized; Execution

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This tool runs commands or code directly on the host, not in an isolated sandbox. Whatever an agent is tricked into running through it acts with the host's full access.

**References:** `AML.T0050` Command and Scripting Interpreter

**Source note:** ATLAS AML.T0050 Command and Scripting Interpreter.

Approve / reject: ______

#### R-0505: Tool changes things without anyone approving each use

**Checked for:** Agent tool.

**Condition:** all of these are true:
   1. **Capabilities** (`capabilities`) includes at least one of *Create or change files* (`file_write`), *Change records* (`database_write`), *Make payments or transactions* (`payment_or_transaction`), *Send messages* (`send_message`), *Change settings* (`configuration_change`)
   2. **Needs approval for each use** (`requires_human_approval`) is no

**Facts tested:** `capabilities`, `requires_human_approval`.

**Techniques:**

- `AML.T0053` AI Agent Tool Invocation, Demonstrated; Execution, Privilege Escalation, Lateral Movement

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This tool changes data, sends messages, moves money or changes settings, and no person approves each use. Any agent that can call it, including one under an attacker's influence, can do those things at once.

**References:** `AML.T0053` AI Agent Tool Invocation

**Source note:** ATLAS AML.T0053 AI Agent Tool Invocation.

Approve / reject: ______

#### R-0506: Tool runs code in a sandbox

**Checked for:** Agent tool.

**Condition:** all of these are true:
   1. **Capabilities** (`capabilities`) includes at least one of *Run shell commands* (`shell_exec`), *Run code* (`code_exec`)
   2. **Runs in isolation** (`sandboxed`) is yes

**Facts tested:** `capabilities`, `sandboxed`.

**Techniques:**

- `AML.T0105` Escape to Host, Realized; Privilege Escalation

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** This tool runs commands or code in a sandbox, which is good practice. The remaining risk is that code run in the sandbox breaks out of it to the host, so the sandbox must be kept up to date.

**References:** `AML.T0105` Escape to Host

**Source note:** ATLAS AML.T0105 Escape to Host.

Approve / reject: ______

### Pipelines and ML platforms (`rules/mapping/supply-chain.yaml`)

#### R-0600: Pipeline processes files or changes from outside the organisation

**Checked for:** AI pipeline.

**Condition:** at least one of these is true:
   1. **Who can start or change it** (`change_access`) is *People outside the organisation* (`external`)
   2. **Handles outside files** (`processes_external_artifacts`) is yes

**Facts tested:** `change_access`, `processes_external_artifacts`.

**Techniques:**

- `AML.T0119` Exploit Automated Artifact Processing Pipeline, Realized; Initial Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This pipeline handles code, models, data or changes that come from outside your organisation. A file built to exploit the processing step can make the pipeline act with its own access, for example to read secrets or change what it builds.

**References:** `AML.T0119` Exploit Automated Artifact Processing Pipeline

**Source note:** ATLAS AML.T0119 Exploit Automated Artifact Processing Pipeline.

Approve / reject: ______

#### R-0601: Pipeline dependencies are not locked to checked versions

**Checked for:** AI pipeline.

**Condition:** **Dependencies locked to checked versions** (`dependencies_pinned`) is no

**Facts tested:** `dependencies_pinned`.

**Techniques:**

- `AML.T0010` Supply Chain Compromise, Realized; Initial Access
- `AML.T0010.001` Software (Supply Chain Compromise), Realized; Initial Access
- `AML.T0011` User Execution, Realized; Execution
- `AML.T0011.001` Malicious Package (User Execution), Realized; Execution
- `AML.T0109` AI Supply Chain Rug Pull, Realized; Defense Evasion

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This pipeline takes whatever version of its packages, base models or containers is current. If a supplier or package is compromised, or a trusted project turns malicious, the bad version enters your pipeline on its next run.

**References:** `AML.T0010.001` Software; `AML.T0011.001` Malicious Package; `AML.T0109` AI Supply Chain Rug Pull

**Source note:** ATLAS AML.T0010.001 targets AI software packages and their dependencies; AML.T0109 pushes a malicious update after adoption.

Approve / reject: ______

#### R-0602: Pipeline can deploy to production and many people or outside input can steer it

**Checked for:** AI pipeline.

**Condition:** all of these are true:
   1. **Can deploy to production** (`holds_deployment_credentials`) is yes
   2. at least one of these is true:
      1. **Who can start or change it** (`change_access`) is one of *Many people in the organisation* (`broad`), *People outside the organisation* (`external`)
      2. **Handles outside files** (`processes_external_artifacts`) is yes

**Facts tested:** `change_access`, `holds_deployment_credentials`, `processes_external_artifacts`.

**Techniques:**

- `AML.T0018` Manipulate AI Model, Realized; AI Attack Adaptation, Persistence
- `AML.T0018.001` Modify AI Model Architecture (Manipulate AI Model), Demonstrated; AI Attack Adaptation, Persistence
- `AML.T0055` Unsecured Credentials, Realized; Credential Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** This pipeline holds keys that deploy to production, and many people or outside input can influence what it does. Whoever steers it can read those keys or use the pipeline to ship a changed model straight into production.

**References:** `AML.T0018` Manipulate AI Model; `AML.T0055` Unsecured Credentials

**Source note:** ATLAS AML.T0018 includes modifying a model artifact to change system behaviour; AML.T0055 covers credentials in environment variables and files.

Approve / reject: ______

#### R-0603: Many people can replace models on the platform

**Checked for:** ML platform.

**Condition:** all of these are true:
   1. **Who can upload or change files** (`publish_access`) is one of *Many people in the organisation* (`broad`), *Anyone* (`public`)
   2. **Kind of platform** (`platform_kind`) includes at least one of *Model registry* (`model_registry`), *Artifact repository* (`artifact_repository`)

**Facts tested:** `platform_kind`, `publish_access`.

**Techniques:**

- `AML.T0010` Supply Chain Compromise, Realized; Initial Access
- `AML.T0010.003` Model Repository (Supply Chain Compromise), Realized; Initial Access
- `AML.T0018` Manipulate AI Model, Realized; AI Attack Adaptation, Persistence
- `AML.T0018.000` Poison AI Model (Manipulate AI Model), Demonstrated; AI Attack Adaptation, Persistence
- `AML.T0018.001` Modify AI Model Architecture (Manipulate AI Model), Demonstrated; AI Attack Adaptation, Persistence

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Many people, or anyone, can upload or replace models on this platform, and other systems take their models from it. A replaced model with changed weights or structure reaches every system that pulls it.

**References:** `AML.T0010.003` Model Repository; `AML.T0018` Manipulate AI Model

**Source note:** ATLAS AML.T0010.003 Model Repository; a registry serves many models, so one weak permission affects them all (ADR 0016).

Approve / reject: ______

#### R-0604: Many people can change datasets on the platform

**Checked for:** ML platform.

**Condition:** all of these are true:
   1. **Who can upload or change files** (`publish_access`) is one of *Many people in the organisation* (`broad`), *Anyone* (`public`)
   2. **Kind of platform** (`platform_kind`) includes at least one of *Dataset store* (`dataset_store`), *Feature store* (`feature_store`)

**Facts tested:** `platform_kind`, `publish_access`.

**Techniques:**

- `AML.T0010` Supply Chain Compromise, Realized; Initial Access
- `AML.T0010.002` Data Repository (Supply Chain Compromise), Realized; Initial Access
- `AML.T0020` Training Data Poisoning, Realized; Persistence
- `AML.T0059` Erode Dataset Integrity, Demonstrated; Impact

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Many people, or anyone, can upload or change data on this platform. Changed data flows into every model trained from it and can teach those models hidden behaviour or lower their quality.

**References:** `AML.T0010.002` Data Repository; `AML.T0020` Training Data Poisoning

**Source note:** ATLAS AML.T0010.002 Data Repository; AML.T0059 Erode Dataset Integrity.

Approve / reject: ______

#### R-0605: Many people can replace container images on the platform

**Checked for:** ML platform.

**Condition:** all of these are true:
   1. **Who can upload or change files** (`publish_access`) is one of *Many people in the organisation* (`broad`), *Anyone* (`public`)
   2. **Kind of platform** (`platform_kind`) includes *Container registry* (`container_registry`)

**Facts tested:** `platform_kind`, `publish_access`.

**Techniques:**

- `AML.T0010` Supply Chain Compromise, Realized; Initial Access
- `AML.T0010.004` Container Registry (Supply Chain Compromise), Demonstrated; Initial Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Many people, or anyone, can push container images to this registry. A pushed image that overwrites an existing name is pulled by people and automated pipelines as if it were the real one.

**References:** `AML.T0010.004` Container Registry

**Source note:** ATLAS AML.T0010.004 Container Registry describes overwriting an existing image name or tag.

Approve / reject: ______

#### R-0606: Model files on the platform are used without being checked

**Checked for:** ML platform.

**Condition:** all of these are true:
   1. **Files checked before use** (`artifacts_checked_before_use`) is no
   2. **Kind of platform** (`platform_kind`) includes at least one of *Model registry* (`model_registry`), *Artifact repository* (`artifact_repository`), *Container registry* (`container_registry`)

**Facts tested:** `artifacts_checked_before_use`, `platform_kind`.

**Techniques:**

- `AML.T0011` User Execution, Realized; Execution
- `AML.T0011.000` Unsafe AI Artifacts (User Execution), Realized; Execution
- `AML.T0112` Machine Compromise, Demonstrated; Impact
- `AML.T0112.001` AI Artifacts (Machine Compromise), Feasible; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Models and other files on this platform are used without being signed or scanned. A harmful file, for example one that runs code when it is loaded, reaches every machine that uses it.

**References:** `AML.T0011.000` Unsafe AI Artifacts; `AML.T0112.001` AI Artifacts

**Source note:** ATLAS AML.T0112.001 notes artifacts in model registries affecting many systems that pull them.

Approve / reject: ______

#### R-0607: Many people can download what the platform stores

**Checked for:** ML platform.

**Condition:** **Who can download files** (`read_access`) is one of *Many people in the organisation* (`broad`), *Anyone* (`public`)

**Facts tested:** `read_access`.

**Techniques:**

- `AML.T0007` Discover AI Artifacts, Demonstrated; Discovery
- `AML.T0025` Exfiltration via Cyber Means, Realized; Exfiltration
- `AML.T0035` AI Artifact Collection, Realized; Collection
- `AML.T0048.004` AI Intellectual Property Theft (External Harms), Realized; Impact

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** Many people, or anyone, can browse and download the models and data on this platform. One stolen account is enough to find and copy them out, which hands over your work and helps an attacker prepare attacks.

**References:** `AML.T0035` AI Artifact Collection; `AML.T0048.004` AI Intellectual Property Theft

**Source note:** ATLAS AML.T0007 discovers artifacts, AML.T0035 collects them, AML.T0025 exfiltrates them, AML.T0048.004 is the resulting IP theft.

Approve / reject: ______

#### R-0608: Anyone can download what the platform stores

**Checked for:** ML platform.

**Condition:** **Who can download files** (`read_access`) is *Anyone* (`public`)

**Facts tested:** `read_access`.

**Techniques:**

- `AML.T0002` Acquire Public AI Artifacts, Realized; Resource Development
- `AML.T0132` Misconfigured or Publicly Exposed AI Services, Demonstrated; Initial Access

**Severity:** high. A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.

**Rationale (shown to customers):** Anyone can download what this platform stores, without being one of your users. Attackers search for such openly readable AI stores and take what they find.

**References:** `AML.T0002` Acquire Public AI Artifacts; `AML.T0132` Misconfigured or Publicly Exposed AI Services

**Source note:** ATLAS AML.T0002 searches public storage for victim artifacts; AML.T0132 covers permissive public access settings.

Approve / reject: ______

#### R-0609: Platform can be signed into from the internet

**Checked for:** ML platform.

**Condition:** **Reachable from the internet** (`internet_exposed`) is yes

**Facts tested:** `internet_exposed`.

**Techniques:**

- `AML.T0012` Valid Accounts, Realized; Initial Access, Privilege Escalation, Lateral Movement

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** This platform can be reached from the internet, so a stolen password or API key is all an attacker needs to reach your models and data.

**References:** `AML.T0012` Valid Accounts

**Source note:** ATLAS AML.T0012 Valid Accounts, including API keys for AI resources.

Approve / reject: ______

#### R-0610: Internet-reachable registry could carry hidden commands

**Checked for:** ML platform.

**Condition:** all of these are true:
   1. **Reachable from the internet** (`internet_exposed`) is yes
   2. **Kind of platform** (`platform_kind`) includes at least one of *Model registry* (`model_registry`), *Artifact repository* (`artifact_repository`), *Dataset store* (`dataset_store`)

**Facts tested:** `internet_exposed`, `platform_kind`.

**Techniques:**

- `AML.T0120` AI Artifact Repository, Realized; Command and Control

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** This store can be reached from the internet and systems inside your network regularly fetch from it. Attackers can hide commands for compromised machines in stored files, and the traffic looks like normal downloads.

**References:** `AML.T0120` AI Artifact Repository

**Source note:** ATLAS AML.T0120 AI Artifact Repository used as a command-and-control channel.

Approve / reject: ______

### Internet exposure (`rules/mapping/exposure.yaml`)

#### R-0700: Reachable from the internet, so scanners can find it

**Checked for:** AI agent, AI application, AI model, MCP server, Knowledge base, ML platform.

**Condition:** **Reachable from the internet** (`internet_exposed`) is yes

**Facts tested:** `internet_exposed`.

**Techniques:**

- `AML.T0000.003` Scan Databases (Search Open Technical Databases), Realized; Reconnaissance
- `AML.T0006` Active Scanning, Realized; Reconnaissance
- `AML.T0006.002` Scan for Exposed AI Infrastructure (Active Scanning), Feasible; Reconnaissance

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** It can be reached from the internet. Internet-wide scanners and search services list reachable AI services, so attackers can find it and identify what it runs without contacting you first.

**References:** `AML.T0000.003` Scan Databases; `AML.T0006.002` Scan for Exposed AI Infrastructure

**Source note:** ATLAS AML.T0000.003 Scan Databases (internet-scan search services) and AML.T0006.002 scanning for exposed AI infrastructure.

Approve / reject: ______

#### R-0701: Reachable from the internet, so flaws in it can be exploited from outside

**Checked for:** AI agent, AI application, AI model, MCP server, Knowledge base, ML platform.

**Condition:** **Reachable from the internet** (`internet_exposed`) is yes

**Facts tested:** `internet_exposed`.

**Techniques:**

- `AML.T0049` Exploit Public-Facing Application, Realized; Initial Access

**Severity:** medium. A real exposure that needs more attacker effort, insider access or a further step before serious harm.

**Rationale (shown to customers):** It can be reached from the internet. Any bug or weak setting in it, or in the software it is built on, can be used by anyone as a way in.

**References:** `AML.T0049` Exploit Public-Facing Application

**Source note:** ATLAS AML.T0049 Exploit Public-Facing Application.

Approve / reject: ______

#### R-0702: Hosted on a provider's platform and reachable from the internet

**Checked for:** AI agent, AI application.

**Condition:** all of these are true:
   1. **Hosting** (`hosting`) is *Run by a provider* (`provider_managed`)
   2. **Reachable from the internet** (`internet_exposed`) is yes

**Facts tested:** `hosting`, `internet_exposed`.

**Techniques:**

- `AML.T0006.000` Enumerate Hosted AI Resources (Active Scanning), Feasible; Reconnaissance
- `AML.T0006.001` Query Platform Metadata APIs (Active Scanning), Feasible; Reconnaissance

**Severity:** low. Mainly helps an attacker find or understand the system; little direct harm on its own.

**Rationale (shown to customers):** It runs on a provider's platform and can be reached from the internet. Such platforms often use predictable addresses and metadata interfaces, which attackers probe to list the agents and services a particular organisation has deployed.

**References:** `AML.T0006.000` Enumerate Hosted AI Resources; `AML.T0006.001` Query Platform Metadata APIs

**Source note:** ATLAS AML.T0006.000 and AML.T0006.001 describe enumerating victim resources on agentic or SaaS platforms.

Approve / reject: ______

## 5. Not decidable

Grouped by the first tactic ATLAS lists for each technique.

### Reconnaissance

| Technique | Reason |
|---|---|
| `AML.T0000` Search Open Technical Databases | The adversary reads public research and documentation; whether it exists does not depend on any fact recorded about the asset. |
| `AML.T0000.000` Journals and Conference Proceedings (Search Open Technical Databases) | The adversary reads journals and conference papers; no fact about the customer's asset makes this more or less possible. |
| `AML.T0000.001` Pre-Print Repositories (Search Open Technical Databases) | The adversary reads pre-print repositories; no fact about the customer's asset makes this more or less possible. |
| `AML.T0000.002` Technical Blogs (Search Open Technical Databases) | The adversary reads technical blogs; no fact about the customer's asset makes this more or less possible. |
| `AML.T0001` Search Open AI Vulnerability Analysis | The adversary studies published vulnerability research on model classes; this is the same for every asset of that class and needs no customer fact. |
| `AML.T0003` Search Victim-Owned Websites | The adversary reads the victim's own websites; what those websites say about AI use is not recorded as an asset fact. |
| `AML.T0004` Search Application Repositories | Needs to know whether the asset is published in an app store; the vocabulary has no distribution-channel fact. Candidate for a later version. |
| `AML.T0087` Gather Victim Identity Information | The adversary gathers information about the victim's staff and identities; this concerns people, not the AI asset. |
| `AML.T0095` Search Open Websites/Domains | The adversary searches public websites and social media about the victim; no AI asset fact describes what is published there. |
| `AML.T0095.000` Code Repositories (Search Open Websites/Domains) | Needs to know whether the asset's code or configuration is in a public code repository; the vocabulary has no such fact. Candidate for a later version. |
| `AML.T0116` Autonomous Reconnaissance | Describes the adversary using their own autonomous agents for reconnaissance; it is a property of the attacker's tooling, not of the customer's asset. |

### Resource Development

| Technique | Reason |
|---|---|
| `AML.T0002.002` AI Agent Configuration (Acquire Public AI Artifacts) | Needs to know whether the agent's configuration files have leaked to a public place; that is found by scanning public sources, not recorded as an asset fact. |
| `AML.T0005.000` Replicate Behavior from Gathered AI Artifacts (Replicate AI Model Behavior) | The adversary builds a stand-in model from public material such as papers and datasets; it happens outside the victim's systems and no asset fact predicts what is public. |
| `AML.T0005.002` Adapt Existing Model to Replicate Behavior (Replicate AI Model Behavior) | The adversary adapts a model of their own to imitate the target; it happens outside the victim's systems. Query access that makes imitation easier is covered by AML.T0005.001. |
| `AML.T0008` Acquire Infrastructure | Acquiring infrastructure happens on the adversary's side and does not depend on the customer's assets. |
| `AML.T0008.000` AI Development Workspaces (Acquire Infrastructure) | The adversary rents compute workspaces for their own attack development; no customer asset fact is involved. |
| `AML.T0008.001` Consumer Hardware (Acquire Infrastructure) | The adversary buys consumer hardware; no customer asset fact is involved. |
| `AML.T0008.002` Domains (Acquire Infrastructure) | The adversary registers domains; no customer asset fact is involved. |
| `AML.T0008.003` Physical Countermeasures (Acquire Infrastructure) | The adversary makes physical countermeasures such as printed patterns; the customer-side exposure is covered by AML.T0041 for models that read the physical world. |
| `AML.T0008.004` Serverless (Acquire Infrastructure) | The adversary sets up serverless infrastructure; no customer asset fact is involved. |
| `AML.T0008.005` AI Service Proxies (Acquire Infrastructure) | The adversary sets up proxies in front of AI services for their own use; no customer asset fact is involved. |
| `AML.T0016` Obtain Capabilities | Obtaining attack capabilities happens on the adversary's side and does not depend on the customer's assets. |
| `AML.T0016.000` Adversarial AI Attack Implementations (Obtain Capabilities) | The adversary obtains published attack code; no customer asset fact is involved. |
| `AML.T0016.001` Software Tools (Obtain Capabilities) | The adversary obtains general software tools; no customer asset fact is involved. |
| `AML.T0016.002` Generative AI (Obtain Capabilities) | The adversary obtains generative AI for their own operations; no customer asset fact is involved. |
| `AML.T0016.003` Exploits (Obtain Capabilities) | The adversary obtains exploits; no customer asset fact is involved. |
| `AML.T0016.004` AI Agent Tools (Obtain Capabilities) | The adversary obtains agent tools for their own agents; the customer's exposure to poisoned tools is covered by AML.T0010.005 and AML.T0115.002. |
| `AML.T0017` Develop Capabilities | Developing attack capabilities happens on the adversary's side and does not depend on the customer's assets. |
| `AML.T0017.000` Adversarial AI Attacks (Develop Capabilities) | The adversary develops adversarial attacks; the customer-side exposure is covered by the AML.T0043 rules on models. |
| `AML.T0017.001` Autonomous Exploit Development (Develop Capabilities) | The adversary's agent develops exploits; this describes the attacker's tooling, not the customer's asset. |
| `AML.T0017.002` AI Agent Tools (Develop Capabilities) | The adversary develops agent tools; the customer's exposure to poisoned tools is covered by AML.T0110 and AML.T0115.002. |
| `AML.T0017.003` Malware (Develop Capabilities) | The adversary develops malware; no AI asset fact is involved. |
| `AML.T0021` Establish Accounts | The adversary creates accounts with services for their operations; the vocabulary does not record whether an AI service allows open sign-up. |
| `AML.T0079` Stage Capabilities | The adversary stages capabilities on infrastructure they control; no customer asset fact is involved. |
| `AML.T0128` Compromise Infrastructure | The adversary compromises third-party infrastructure to use in attacks; no customer asset fact is involved. |
| `AML.T0139` Compromise Accounts | The adversary compromises accounts at services to support operations; which accounts are at risk is not an AI asset fact. |

### AI Attack Adaptation

| Technique | Reason |
|---|---|
| `AML.T0117` Autonomous Attack-Path Adaptation | Describes how the adversary's own autonomous agents plan attack paths; it is a property of the attacker's tooling. |
| `AML.T0118` Autonomous AI Agent Communication | Describes communication between the adversary's own autonomous agents; it is a property of the attacker's tooling. |
| `AML.T0118.000` Communication via Shared Artifacts (Autonomous AI Agent Communication) | Describes the adversary's agents coordinating through shared artifacts; it is a property of the attacker's tooling. |
| `AML.T0118.001` Direct Agent Communication (Autonomous AI Agent Communication) | Describes the adversary's agents talking directly to each other; it is a property of the attacker's tooling. Spreading instructions between the customer's agents is covered by AML.T0143. |
| `AML.T0124` Autonomous Attack Orchestration | Describes the adversary orchestrating several autonomous agents; it is a property of the attacker's tooling. |

### Initial Access

| Technique | Reason |
|---|---|
| `AML.T0010.000` Hardware (Supply Chain Compromise) | Needs facts about the hardware the AI runs on and its supply chain; the vocabulary records no hardware facts (generic infrastructure is out of scope, ADR 0009). |
| `AML.T0052.001` Deepfake-Assisted Phishing (Phishing) | Deepfake phishing targets people with synthetic voice or video; the customer's AI assets do not make it more or less likely, and staff exposure is not an asset fact. |

### Execution

| Technique | Reason |
|---|---|
| `AML.T0103` Deploy AI Agent | Needs to know who may create and launch new agents in the environment; the vocabulary records existing agents, not platform permissions to create them. Candidate for a later version. |

### Persistence

| Technique | Reason |
|---|---|
| `AML.T0121` AI Agent Environment Reconstruction | Describes the adversary's autonomous agent rebuilding its own working environment after disruption; no customer asset fact predicts it. |
| `AML.T0125` Create Account | Creating accounts for persistence depends on identity system permissions the adversary already holds; the vocabulary does not record them. |

### Defense Evasion

| Technique | Reason |
|---|---|
| `AML.T0097` Virtualization/Sandbox Evasion | Malware detecting analysis sandboxes is a property of the adversary's code, not of the customer's AI asset. |
| `AML.T0107` Exploitation for Defense Evasion | Exploiting vulnerabilities in defensive software depends on unpatched software, which the vocabulary does not record. |
| `AML.T0140` Centralized AI Service Request Routing | Describes the adversary spreading requests across many accounts to evade AI provider enforcement; it concerns AI service providers' abuse detection, not the customer's assets. |
| `AML.T0141` AI Service Request Metadata Sanitization | Describes the adversary stripping metadata from requests to AI services; it concerns AI service providers' abuse detection, not the customer's assets. |

### Credential Access

| Technique | Reason |
|---|---|
| `AML.T0106` Exploitation for Credential Access | Exploiting software vulnerabilities to collect credentials depends on unpatched software, which the vocabulary does not record. |

### Lateral Movement

| Technique | Reason |
|---|---|
| `AML.T0091.001` Web Session Cookie (Use Alternate Authentication Material) | Reusing stolen web session cookies applies to any signed-in web application; nothing AI-specific in the vocabulary decides it. Cookie theft through browsing agents is covered by AML.T0113. |

### Collection

| Technique | Reason |
|---|---|
| `AML.T0127` Data Staged | Staging collected data before exfiltration is an intermediate step on compromised systems; the collection and exfiltration steps that AI assets enable are covered by their own rules. |

### Command and Control

| Technique | Reason |
|---|---|
| `AML.T0072` Cyber Communication Channel | A command-and-control channel on a compromised host is generic intrusion activity; the AI-specific channels are covered by AML.T0108 and AML.T0120. |
| `AML.T0096` AI Service API | Using an AI service's API as a command channel needs malware already on a victim host; no AI asset fact predicts it. |
| `AML.T0114` AI Service Web Interface | Malware using a public AI assistant's web interface as a relay concerns the adversary's malware and a third-party service, not the customer's AI asset. |

## 6. Vocabulary

Version 1. Nine asset types and the link set exactly as ADR 0016 and handoff A3 item 3. Attributes marked **new** are added by the Curator; the others are reserved names from ADR 0009 with their type and asset types unchanged. One value is added to a reserved attribute: `origins` gets `public_repository`.

| Attribute | Type | Asset types | Allowed values | Question shown to customers |
|---|---|---|---|---|
| `environment` | enum | all nine | `production` Production, `staging` Staging or test, `development` Development, `research` Research | Where is it used - in production, staging, development or research? |
| `hosting` | enum | all nine | `provider_managed` Run by a provider, `self_hosted_cloud` Your own cloud setup, `on_premises` Your own data centre, `on_device` On a laptop, phone or device | Who runs it and where - a provider, your own cloud account, your own data centre, or on people's devices? |
| `internet_exposed` | bool | all nine | yes / no | Can it be reached from the public internet, even if a password or key is needed? |
| `data_sensitivity` | enum | all nine | `public` Public, `internal` Internal, `confidential` Confidential, `restricted` Restricted | What is the most sensitive information it handles or can reach - public, internal, confidential or restricted? |
| `handles_personal_data` | bool | all nine | yes / no | Does it process information about identifiable people, such as names, email addresses or customer records? |
| `supplier` | enum | all nine | `in_house` Built in-house, `third_party_vetted` Vendor you have checked, `third_party_unvetted` Vendor you have not checked, `open_source_community` Open-source community | Who supplies it - your own organisation, a vendor you have checked, a vendor you have not checked, or an open-source community? |
| `autonomy` | enum | agent | `suggest_only` Only suggests, `human_approves_actions` A person approves each action, `autonomous` Acts on its own | Does it only suggest, does a person approve each action it takes, or does it act on its own? |
| `reads_untrusted_input` | bool | agent, application | yes / no | Does it read content from outside your organisation's control, such as web pages, emails, uploaded files or third-party documents? |
| `input_channels` | set | agent, application | `internal_users` Staff, `external_users` Signed-in customers or partners, `anonymous_public` Anyone on the internet, `email` Email, `web_content` Web pages, `documents_and_files` Documents and files, `api_clients` Other programs through an API, `other_agents` Other AI agents, `code_repositories` Code repositories | Where does its input come from? Choose every source that applies. |
| `output_handling` | set | agent, application | `shown_as_plain_text` Shown as plain text, `rendered_as_markdown_or_html` Shown with formatting, links or images, `executed_as_code` Run as code or commands, `passed_to_tools` Passed to tools, `sent_to_other_systems` Sent to other systems | What happens to what it produces? Choose every way its output is used. |
| `capabilities` | set | agent, tool, mcp_server | `shell_exec` Run shell commands, `code_exec` Run code, `file_read` Read files, `file_write` Create or change files, `network_request` Make web or network requests, `send_message` Send messages, `database_read` Read records, `database_write` Change records, `payment_or_transaction` Make payments or transactions, `browser_control` Control a web browser, `credential_access` Read passwords or keys, `configuration_change` Change settings, `memory_write` Write to long-term memory | What can it do by itself? Choose every capability that applies, or none. |
| `effective_capabilities` | set | agent | `shell_exec` Run shell commands, `code_exec` Run code, `file_read` Read files, `file_write` Create or change files, `network_request` Make web or network requests, `send_message` Send messages, `database_read` Read records, `database_write` Change records, `payment_or_transaction` Make payments or transactions, `browser_control` Control a web browser, `credential_access` Read passwords or keys, `configuration_change` Change settings, `memory_write` Write to long-term memory | *(worked out by AEGIS, never asked)* |
| `has_persistent_memory` | bool | agent | yes / no | Does it keep notes or memories that it reads again in later, separate sessions? |
| `credential_access` | enum | agent | `none` None, `scoped` Narrow, `broad` Broad | How much can the passwords, keys or tokens it holds reach - none, only what its task needs, or much more? |
| `can_change_own_configuration` | bool | agent | yes / no | Can it change its own instructions, tools or settings? |
| `activation_triggers` **new** | set | agent | `user_request` A person asks, `schedule` On a schedule, `internal_event` An event inside your systems, `external_message` A message from outside | What makes it start working? Choose every trigger that applies. |
| `credentials_in_configuration` **new** | bool | agent, mcp_server | yes / no | Are passwords, API keys or tokens written in plain text in its configuration files or settings? |
| `keeps_conversation_history` **new** | bool | agent, application | yes / no | Does it keep past conversations so that they can be continued or read again later? |
| `accepts_prompt_in_link` **new** | bool | agent, application | yes / no | Can someone open it through a web link that already contains a question or instruction, for example an address ending in ?q=...? |
| `audience` | enum | application | `internal_users` Staff, `customers` Customers or partners, `anonymous_public` Anyone | Who uses it - only your staff, signed-in customers or partners, or anyone? |
| `model_kind` | enum | model | `generative_text` Generates text, `generative_multimodal` Generates or reads several media, `predictive` Classifies or predicts, `embedding` Turns content into vectors | What does the model do - generate text, handle images or audio as well, classify or predict, or turn content into vectors for search? |
| `weights_source` | enum | model | `trained_in_house` Trained by you, `fine_tuned_in_house` Fine-tuned by you, `public_model_hub` Downloaded from a public hub, `vendor_api_only` Used only through a vendor's API | Where does the model come from - trained by you, fine-tuned by you, downloaded from a public hub, or only used through a vendor's API? |
| `artifact_format` | enum | model | `safetensors` Safetensors, `pickle_based` Pickle-based, `onnx` ONNX, `gguf` GGUF, `other` Another format, `not_applicable` No model files | In which file format are the model files you load stored? |
| `inference_api_exposure` | enum | model | `none` Not offered as an API, `internal` Internal API, `authenticated_external` External API with keys, `public` Public API | Who can send requests to the model directly - nobody, only internal systems, outside parties with a key, or anyone? |
| `returns_confidence_scores` | bool | model | yes / no | Does it return confidence scores, probabilities or similar numbers to the people or systems that call it? |
| `learns_from_production_data` | bool | model | yes / no | Is it retrained or fine-tuned on data collected while it is in use, such as user feedback or conversations? |
| `security_decisions` **new** | set | model | `fraud_detection` Fraud or abuse detection, `malware_or_intrusion_detection` Malware or intrusion detection, `content_moderation` Content moderation, `identity_verification` Identity verification | Does it make any of these security or trust decisions? Choose every one that applies, or none. |
| `processes_physical_world_input` **new** | bool | model | yes / no | Does it take input captured from the physical world, such as camera images, audio recordings or sensor readings? |
| `origins` | set | dataset | `internal` Your own data, `public_web` Collected from the web, `public_repository` Downloaded from a public dataset hub, `third_party_licensed` Bought or licensed, `user_contributed` From users, `synthetic` Generated | Where does the data come from? Choose every source that applies. |
| `used_for` | set | dataset | `training` Training, `fine_tuning` Fine-tuning, `evaluation` Testing, `retrieval` Retrieval | What is the data used for? Choose every use that applies. |
| `provenance_verified` | bool | dataset | yes / no | Has someone checked where the data came from and that it has not been changed, for example with checksums or signed manifests? |
| `write_access` | enum | dataset, knowledge_base | `restricted` A small named group, `broad` Many people or outsiders | Who can add to or change its content - a small named group, or many people? |
| `requires_human_approval` | bool | tool | yes / no | Must a person approve every single use of this tool before it runs? |
| `sandboxed` | bool | tool | yes / no | Does it run isolated from the host computer and network, for example in a locked-down container or sandbox? |
| `transport` | enum | mcp_server | `stdio` Local process, `streamable_http` Over the network (HTTP), `sse` Over the network (SSE) | Does it run as a local program next to the agent, or do agents connect to it over the network? |
| `authentication` | enum | mcp_server | `none` No sign-in, `static_secret` Shared key, `oauth` OAuth sign-in | How do callers prove who they are - not at all, with a fixed shared key, or with OAuth sign-in? |
| `tool_definitions_pinned` | bool | mcp_server | yes / no | Have its tool descriptions been reviewed and locked, so the server cannot change them without you noticing? |
| `content_sources` | set | knowledge_base | `internal_curated` Checked internal documents, `user_uploads` User uploads, `public_web` Web pages, `third_party_feeds` Outside feeds, `email_or_chat` Emails or chats | Where does its content come from? Choose every source that applies. |
| `retrieval_access_control` | bool | knowledge_base | yes / no | When it looks up content for someone, does it only return what that person is allowed to see? |
| `may_contain_secrets` **new** | bool | knowledge_base | yes / no | Could its content include passwords, API keys or other secrets, for example from wiki pages, tickets or chats where people pasted them? |
| `change_access` **new** | enum | pipeline | `restricted` A small named group, `broad` Many people in the organisation, `external` People outside the organisation | Who can start this pipeline or change what it does - a small named group, many people in your organisation, or people outside it? |
| `processes_external_artifacts` **new** | bool | pipeline | yes / no | Does it load or run code, models, data or other files that come from outside your organisation? |
| `dependencies_pinned` **new** | bool | pipeline | yes / no | Are the software packages, base models and containers it uses locked to exact, checked versions (for example by hash), so an update cannot slip in? |
| `holds_deployment_credentials` **new** | bool | pipeline | yes / no | Does it hold keys or credentials that let it publish or deploy to production? |
| `platform_kind` **new** | set | ml_platform | `model_registry` Model registry, `artifact_repository` Artifact repository, `container_registry` Container registry, `dataset_store` Dataset store, `feature_store` Feature store, `notebook_workspace` Notebook or development workspace, `experiment_tracker` Experiment tracker, `model_serving` Model serving | What does this platform do? Choose every role that applies. |
| `publish_access` **new** | enum | ml_platform | `restricted` A small named group, `broad` Many people in the organisation, `public` Anyone | Who can upload new files to it or replace existing ones - a small named group, many people in your organisation, or anyone? |
| `read_access` **new** | enum | ml_platform | `restricted` A small named group, `broad` Many people in the organisation, `public` Anyone | Who can see and download what it stores - a small named group, many people in your organisation, or anyone? |
| `artifacts_checked_before_use` **new** | bool | ml_platform | yes / no | Are models and other files signed or scanned before anyone uses them? |

## 7. ID-change map

Re-checked on 2026-11-17: each `from` is absent from ATLAS-2026.10.yaml, each `to` is present with the name its source quotes, and each source sentence was found in the upstream CHANGELOG.md (2026.07 and 2026.10 entries). No entry changed except the note on `AML.T0024.002`.

| From | To | Release | Source | Note |
|---|---|---|---|---|
| `AML.T0019` | `AML.T0115.000` Datasets | 2026.07 | atlas-data CHANGELOG.md, 2026.07: Previously "Publish Poisoned Datasets" (AML.T0019) |  |
| `AML.T0058` | `AML.T0115.001` Models | 2026.07 | atlas-data CHANGELOG.md, 2026.07: Previously "Publish Poisoned Models" (AML.T0058) |  |
| `AML.T0104` | `AML.T0115.002` AI Agent Tools | 2026.07 | atlas-data CHANGELOG.md, 2026.07: Previously "Publish Poisoned AI Agent Tool" (AML.T0104) |  |
| `AML.T0056` | `AML.T0085.003` System Instructions | 2026.10 | atlas-data CHANGELOG.md, 2026.10: moved from "Extract LLM System Prompt" (AML.T0056) |  |
| `AML.T0057` | `AML.T0085.002` Conversation Context and Memory | 2026.10 | atlas-data CHANGELOG.md, 2026.10: moved from "LLM Data Leakage" (AML.T0057) |  |
| `AML.T0024.000` | `AML.T0137.000` Infer Membership | 2026.10 | atlas-data CHANGELOG.md, 2026.10: moved from "Exfiltration via AI Inference API: Infer Training Data Membership" (AML.T0024.000) |  |
| `AML.T0024.001` | `AML.T0137.002` Invert AI Model | 2026.10 | atlas-data CHANGELOG.md, 2026.10: moved from "Exfiltration via AI Inference API: Invert AI Model" (AML.T0024.001) |  |
| `AML.T0024.002` | removed, no successor | 2026.10 | atlas-data CHANGELOG.md, 2026.10 does not mention AML.T0024.002 (formerly "Extract AI Model"); its removal was found by comparing ATLAS-2026.09.yaml with ATLAS-2026.10.yaml | Kept as removed with no successor. The 2026.10 changelog names successors for AML.T0024.000 and .001 but none for .002, and it does not mention AML.T0024.002 at all. Its old meaning (extracting a model through its inference API) now falls under AML.T0005.001 Replicate Behavior from Model Outputs and partly AML.T0144 Recover AI Model Internals, both changed or added in 2026.10, but upstream does not say so and a guess cannot be the record (ADR 0007). Revisit if a later changelog states a successor. |

## 8. Reference agents

Computed by the Curator's reference script with the semantics of handoff A6, A7 and ADR 0017 (phase 1: no controls, so residual equals inherent). The engine's golden snapshots are the authority; they must agree with `expected.yaml` in each case folder. Score per technique = severity weight x maturity weight x data sensitivity weight. Facts marked "Curator added" are answers to new vocabulary questions that the handoff did not list.

### ra-1-support-inbox: Support inbox assistant (`ra1-agent`)

Score **1041**, rating **critical**; up to **48** more if open questions are answered unfavourably (potential rating high). Data sensitivity: confidential.

Capabilities including connected tools: present send_message, database_read, database_write; unknown none.

| Technique | Status | Severity | Score | Rules |
|---|---|---|---|---|
| `AML.T0086` Exfiltration via AI Agent Tool Invocation | applies | critical | 45 | R-0004 |
| `AML.T0051` LLM Prompt Injection | applies | high | 36 | R-0020, R-0021 |
| `AML.T0051.000` Direct (LLM Prompt Injection) | applies | high | 36 | R-0021 |
| `AML.T0051.001` Indirect (LLM Prompt Injection) | applies | high | 36 | R-0020 |
| `AML.T0052` Phishing | applies | high | 36 | R-0006 |
| `AML.T0052.000` Spearphishing via Social Engineering LLM (Phishing) | applies | high | 36 | R-0006 |
| `AML.T0054` LLM Jailbreak | applies | high | 36 | R-0021 |
| `AML.T0065` LLM Prompt Crafting | applies | high | 36 | R-0021 |
| `AML.T0068` LLM Prompt Obfuscation | applies | high | 36 | R-0020 |
| `AML.T0101` Data Destruction via AI Agent Tool Invocation | applies | high | 36 | R-0003 |
| `AML.T0136` Exfiltration via AI User Interface | applies | high | 36 | R-0204 |
| `AML.T0138` Indicator Removal | applies | high | 36 | R-0003 |
| `AML.T0053` AI Agent Tool Invocation | applies | critical | 30 | R-0003, R-0004 |
| `AML.T0036` Data from Information Repositories | applies | medium | 27 | R-0009 |
| `AML.T0048` External Harms | applies | medium | 27 | R-0203 |
| `AML.T0048.002` Societal Harm (External Harms) | applies | medium | 27 | R-0203 |
| `AML.T0048.003` User Harm (External Harms) | applies | medium | 27 | R-0203 |
| `AML.T0073` Impersonation | applies | medium | 27 | R-0029 |
| `AML.T0126` Automated Collection | applies | medium | 27 | R-0007 |
| `AML.T0051.002` Triggered (LLM Prompt Injection) | applies | high | 24 | R-0026 |
| `AML.T0085` Data from AI Services | applies | high | 24 | R-0007, R-0204 |
| `AML.T0094` Delay Execution of LLM Instructions | applies | high | 24 | R-0026 |
| `AML.T0029` Denial of AI Service | applies | medium | 18 | R-0206 |
| `AML.T0047` AI-Enabled Product or Service | applies | low | 18 | R-0205 |
| `AML.T0048.001` Reputational Harm (External Harms) | applies | medium | 18 | R-0203 |
| `AML.T0061` LLM Prompt Self-Replication | applies | medium | 18 | R-0035 |
| `AML.T0063` Discover AI Model Outputs | applies | low | 18 | R-0205 |
| `AML.T0069` Discover LLM System Information | applies | medium | 18 | R-0022 |
| `AML.T0069.000` Special Character Sets (Discover LLM System Information) | applies | medium | 18 | R-0022 |
| `AML.T0069.001` System Instruction Keywords (Discover LLM System Information) | applies | medium | 18 | R-0022 |
| `AML.T0069.002` System Prompt (Discover LLM System Information) | applies | medium | 18 | R-0022 |
| `AML.T0085.001` AI Agent Tools (Data from AI Services) | applies | medium | 18 | R-0007 |
| `AML.T0093` Prompt Infiltration via Public-Facing Application | applies | low | 18 | R-0025 |
| `AML.T0143` LLM Prompt Propagation | applies | medium | 18 | R-0035 |
| `AML.T0006.003` Probe AI Agent Trigger Channels (Active Scanning) | applies | low | 12 | R-0025 |
| `AML.T0084` Discover AI Agent Configuration | applies | low | 12 | R-0023 |
| `AML.T0084.000` Embedded Knowledge (Discover AI Agent Configuration) | applies | low | 12 | R-0024 |
| `AML.T0084.001` Tool Definitions (Discover AI Agent Configuration) | applies | low | 12 | R-0023 |
| `AML.T0084.002` Activation Triggers (Discover AI Agent Configuration) | applies | low | 12 | R-0025 |
| `AML.T0034` Cost Harvesting | applies | medium | 9 | R-0019, R-0206 |
| `AML.T0034.000` Excessive Queries (Cost Harvesting) | applies | medium | 9 | R-0206 |
| `AML.T0034.001` Resource-Intensive Queries (Cost Harvesting) | applies | medium | 9 | R-0206 |
| `AML.T0034.002` Agentic Resource Consumption (Cost Harvesting) | applies | medium | 9 | R-0019 |
| `AML.T0085.003` System Instructions (Data from AI Services) | applies | medium | 9 | R-0022 |
| `AML.T0099` AI Agent Tool Data Poisoning | applies | medium | 9 | R-0031 |
| `AML.T0133` Discover AI Agent Runtime Capabilities | applies | low | 6 | R-0023 |
| `AML.T0011.002` Poisoned AI Agent Tool (User Execution) | undetermined | high | 36 | R-0030 |
| `AML.T0110.002` Runtime Response (AI Agent Tool Poisoning) | undetermined | high | 12 | R-0030 |

Open questions: `tool:ra1-crm.supplier`, `tool:ra1-reply.supplier`

Other assets in this case:

- `ra1-crm` CRM lookup and update: score 24 (high), potential 416 (critical), 1 applying and 9 undetermined techniques; questions: `data_sensitivity`, `supplier`
- `ra1-kb` Past tickets index: score 224 (critical), potential 124 (high), 7 applying and 5 undetermined techniques; questions: `data_sensitivity`, `internet_exposed`, `may_contain_secrets`
- `ra1-model` Vendor chat model: score 0 (none), potential 69 (high), 0 applying and 4 undetermined techniques; questions: `internet_exposed`
- `ra1-reply` Send email reply: score 24 (high), potential 416 (critical), 1 applying and 9 undetermined techniques; questions: `data_sensitivity`, `supplier`

### ra-2-coding-agent: Coding assistant (`ra2-agent`)

Score **634**, rating **high**; up to **8** more if open questions are answered unfavourably (potential rating low). Data sensitivity: internal.

Capabilities including connected tools: present shell_exec, file_read, file_write, network_request; unknown none.

| Technique | Status | Severity | Score | Rules |
|---|---|---|---|---|
| `AML.T0011.002` Poisoned AI Agent Tool (User Execution) | applies | high | 24 | R-0030 |
| `AML.T0051` LLM Prompt Injection | applies | high | 24 | R-0020 |
| `AML.T0051.001` Indirect (LLM Prompt Injection) | applies | high | 24 | R-0020 |
| `AML.T0055` Unsecured Credentials | applies | high | 24 | R-0013 |
| `AML.T0068` LLM Prompt Obfuscation | applies | high | 24 | R-0020 |
| `AML.T0080` AI Agent Context Poisoning | applies | high | 24 | R-0014 |
| `AML.T0080.000` Memory (AI Agent Context Poisoning) | applies | high | 24 | R-0014 |
| `AML.T0091` Use Alternate Authentication Material | applies | high | 24 | R-0012 |
| `AML.T0091.000` Application Access Token (Use Alternate Authentication Material) | applies | high | 24 | R-0012 |
| `AML.T0142` Event Triggered Execution | applies | high | 24 | R-0015 |
| `AML.T0037` Data from Local System | applies | medium | 18 | R-0008 |
| `AML.T0050` Command and Scripting Interpreter | applies | medium | 18 | R-0002 |
| `AML.T0122` Exploitation of Remote Services | applies | medium | 18 | R-0010 |
| `AML.T0126` Automated Collection | applies | medium | 18 | R-0007 |
| `AML.T0081` Modify AI Agent Configuration | applies | high | 16 | R-0015 |
| `AML.T0083` Credentials from AI Agent Configuration | applies | high | 16 | R-0013 |
| `AML.T0085.002` Conversation Context and Memory (Data from AI Services) | applies | high | 16 | R-0014, R-0036 |
| `AML.T0090` OS Credential Dumping | applies | high | 16 | R-0016 |
| `AML.T0094` Delay Execution of LLM Instructions | applies | high | 16 | R-0014 |
| `AML.T0098` AI Agent Tool Credential Harvesting | applies | high | 16 | R-0012 |
| `AML.T0108` AI Agent | applies | high | 16 | R-0011 |
| `AML.T0112` Machine Compromise | applies | high | 16 | R-0016 |
| `AML.T0112.000` Local AI Agent (Machine Compromise) | applies | high | 16 | R-0016 |
| `AML.T0053` AI Agent Tool Invocation | applies | medium | 12 | R-0002 |
| `AML.T0060` Publish Hallucinated Entities | applies | medium | 12 | R-0200 |
| `AML.T0061` LLM Prompt Self-Replication | applies | medium | 12 | R-0035 |
| `AML.T0062` Discover LLM Hallucinations | applies | medium | 12 | R-0200 |
| `AML.T0075` Enterprise Resource Discovery | applies | low | 12 | R-0017 |
| `AML.T0078` Drive-by Compromise | applies | medium | 12 | R-0027 |
| `AML.T0080.001` Thread (AI Agent Context Poisoning) | applies | medium | 12 | R-0036 |
| `AML.T0085` Data from AI Services | applies | medium | 12 | R-0007 |
| `AML.T0085.001` AI Agent Tools (Data from AI Services) | applies | medium | 12 | R-0007 |
| `AML.T0089` Enterprise Environment Discovery | applies | low | 12 | R-0017 |
| `AML.T0092` Manipulate User LLM Chat History | applies | medium | 12 | R-0036 |
| `AML.T0143` LLM Prompt Propagation | applies | medium | 12 | R-0035 |
| `AML.T0007` Discover AI Artifacts | applies | low | 8 | R-0017 |
| `AML.T0084.003` Call Chains (Discover AI Agent Configuration) | applies | low | 8 | R-0017 |
| `AML.T0110.002` Runtime Response (AI Agent Tool Poisoning) | applies | high | 8 | R-0030 |
| `AML.T0134` AI Targeted Cloaking | applies | medium | 6 | R-0027 |
| `AML.T0046` Spamming AI System with Chaff Data | applies | low | 4 | R-0018 |
| `AML.T0145` Poison AI Agent Learning Environment | undetermined | high | 8 | R-0032 |

Open questions: `model:ra2-model.learns_from_production_data`

Other assets in this case:

- `ra2-mcp` Community shell MCP server: score 496 (critical), potential 172 (critical), 11 applying and 6 undetermined techniques; questions: `data_sensitivity`, `credentials_in_configuration`, `internet_exposed`
- `ra2-model` Vendor code model: score 0 (none), potential 92 (high), 0 applying and 4 undetermined techniques; questions: `data_sensitivity`, `internet_exposed`
- `ra2-shell` Run command: score 36 (high), potential 416 (critical), 1 applying and 9 undetermined techniques; questions: `data_sensitivity`, `supplier`

### ra-3-research-summariser: Research summariser (`ra3-agent`)

Score **66**, rating **medium**; up to **0** more if open questions are answered unfavourably (potential rating none). Data sensitivity: public.

Capabilities including connected tools: present none; unknown none.

| Technique | Status | Severity | Score | Rules |
|---|---|---|---|---|
| `AML.T0051` LLM Prompt Injection | applies | high | 12 | R-0020 |
| `AML.T0051.001` Indirect (LLM Prompt Injection) | applies | high | 12 | R-0020 |
| `AML.T0068` LLM Prompt Obfuscation | applies | high | 12 | R-0020 |
| `AML.T0130` AI Agent Response Biasing | applies | medium | 9 | R-0034 |
| `AML.T0067` LLM Trusted Output Components Manipulation | applies | medium | 6 | R-0034 |
| `AML.T0067.000` Citations (LLM Trusted Output Components Manipulation) | applies | medium | 6 | R-0034 |
| `AML.T0078` Drive-by Compromise | applies | medium | 6 | R-0027 |
| `AML.T0134` AI Targeted Cloaking | applies | medium | 3 | R-0027 |

Open questions: none

Other assets in this case:

- `ra3-model` Vendor chat model: score 0 (none), potential 92 (high), 0 applying and 4 undetermined techniques; questions: `data_sensitivity`, `internet_exposed`

### ra-4-payments-ops: Payments operations agent (`ra4-agent`)

Score **884**, rating **critical**; up to **64** more if open questions are answered unfavourably (potential rating critical). Data sensitivity: restricted.

Capabilities including connected tools: present database_read, database_write, payment_or_transaction; unknown none.

| Technique | Status | Severity | Score | Rules |
|---|---|---|---|---|
| `AML.T0048` External Harms | applies | critical | 60 | R-0005 |
| `AML.T0048.000` Financial Harm (External Harms) | applies | critical | 60 | R-0005 |
| `AML.T0051` LLM Prompt Injection | applies | high | 48 | R-0020 |
| `AML.T0051.001` Indirect (LLM Prompt Injection) | applies | high | 48 | R-0020 |
| `AML.T0068` LLM Prompt Obfuscation | applies | high | 48 | R-0020 |
| `AML.T0091` Use Alternate Authentication Material | applies | high | 48 | R-0012 |
| `AML.T0091.000` Application Access Token (Use Alternate Authentication Material) | applies | high | 48 | R-0012 |
| `AML.T0101` Data Destruction via AI Agent Tool Invocation | applies | high | 48 | R-0003 |
| `AML.T0138` Indicator Removal | applies | high | 48 | R-0003 |
| `AML.T0053` AI Agent Tool Invocation | applies | critical | 40 | R-0003, R-0005 |
| `AML.T0036` Data from Information Repositories | applies | medium | 36 | R-0009 |
| `AML.T0073` Impersonation | applies | medium | 36 | R-0029 |
| `AML.T0126` Automated Collection | applies | medium | 36 | R-0007 |
| `AML.T0051.002` Triggered (LLM Prompt Injection) | applies | high | 32 | R-0026 |
| `AML.T0094` Delay Execution of LLM Instructions | applies | high | 32 | R-0026 |
| `AML.T0098` AI Agent Tool Credential Harvesting | applies | high | 32 | R-0012 |
| `AML.T0047` AI-Enabled Product or Service | applies | low | 24 | R-0205 |
| `AML.T0061` LLM Prompt Self-Replication | applies | medium | 24 | R-0035 |
| `AML.T0063` Discover AI Model Outputs | applies | low | 24 | R-0205 |
| `AML.T0085` Data from AI Services | applies | medium | 24 | R-0007 |
| `AML.T0085.001` AI Agent Tools (Data from AI Services) | applies | medium | 24 | R-0007 |
| `AML.T0143` LLM Prompt Propagation | applies | medium | 24 | R-0035 |
| `AML.T0145` Poison AI Agent Learning Environment | applies | high | 16 | R-0032 |
| `AML.T0034` Cost Harvesting | applies | medium | 12 | R-0019 |
| `AML.T0034.002` Agentic Resource Consumption (Cost Harvesting) | applies | medium | 12 | R-0019 |
| `AML.T0011.002` Poisoned AI Agent Tool (User Execution) | undetermined | high | 48 | R-0030 |
| `AML.T0110.002` Runtime Response (AI Agent Tool Poisoning) | undetermined | high | 16 | R-0030 |

Open questions: `tool:ra4-ledger.supplier`

Other assets in this case:

- `ra4-data` Payment instructions corpus: score 80 (critical), potential 0 (none), 2 applying and 0 undetermined techniques; questions: none
- `ra4-intake` Document intake agent: score 459 (high), potential 396 (high), 24 applying and 19 undetermined techniques; questions: `accepts_prompt_in_link`, `can_change_own_configuration`, `credentials_in_configuration`, `has_persistent_memory`, `hosting`, `internet_exposed`, `keeps_conversation_history`
- `ra4-ledger` Ledger write: score 24 (high), potential 416 (critical), 1 applying and 9 undetermined techniques; questions: `data_sensitivity`, `supplier`
- `ra4-model` Fine-tuned payments model: score 512 (critical), potential 92 (high), 13 applying and 4 undetermined techniques; questions: `data_sensitivity`, `internet_exposed`
- `ra4-pipeline` Fine-tuning pipeline: score 308 (critical), potential 0 (none), 8 applying and 0 undetermined techniques; questions: `data_sensitivity`
- `ra4-registry` Model and data registry: score 728 (critical), potential 0 (none), 22 applying and 0 undetermined techniques; questions: `data_sensitivity`

### ra-5-public-chatbot: Website chatbot (`ra5-agent`)

Score **768**, rating **critical**; up to **2092** more if open questions are answered unfavourably (potential rating critical). Data sensitivity: not answered (assumed restricted).

Capabilities including connected tools: present none; unknown shell_exec, code_exec, file_read, file_write, network_request, send_message, database_read, database_write, payment_or_transaction, browser_control, credential_access, configuration_change, memory_write.

| Technique | Status | Severity | Score | Rules |
|---|---|---|---|---|
| `AML.T0051` LLM Prompt Injection | applies | high | 48 | R-0020, R-0021 |
| `AML.T0051.000` Direct (LLM Prompt Injection) | applies | high | 48 | R-0021 |
| `AML.T0051.001` Indirect (LLM Prompt Injection) | applies | high | 48 | R-0020 |
| `AML.T0054` LLM Jailbreak | applies | high | 48 | R-0021 |
| `AML.T0065` LLM Prompt Crafting | applies | high | 48 | R-0021 |
| `AML.T0068` LLM Prompt Obfuscation | applies | high | 48 | R-0020 |
| `AML.T0048` External Harms | applies | medium | 36 | R-0203 |
| `AML.T0048.002` Societal Harm (External Harms) | applies | medium | 36 | R-0203 |
| `AML.T0048.003` User Harm (External Harms) | applies | medium | 36 | R-0203 |
| `AML.T0049` Exploit Public-Facing Application | applies | medium | 36 | R-0701 |
| `AML.T0000.003` Scan Databases (Search Open Technical Databases) | applies | low | 24 | R-0700 |
| `AML.T0006` Active Scanning | applies | low | 24 | R-0700 |
| `AML.T0029` Denial of AI Service | applies | medium | 24 | R-0206 |
| `AML.T0047` AI-Enabled Product or Service | applies | low | 24 | R-0205 |
| `AML.T0048.001` Reputational Harm (External Harms) | applies | medium | 24 | R-0203 |
| `AML.T0063` Discover AI Model Outputs | applies | low | 24 | R-0205 |
| `AML.T0069` Discover LLM System Information | applies | medium | 24 | R-0022 |
| `AML.T0069.000` Special Character Sets (Discover LLM System Information) | applies | medium | 24 | R-0022 |
| `AML.T0069.001` System Instruction Keywords (Discover LLM System Information) | applies | medium | 24 | R-0022 |
| `AML.T0069.002` System Prompt (Discover LLM System Information) | applies | medium | 24 | R-0022 |
| `AML.T0084` Discover AI Agent Configuration | applies | low | 16 | R-0023 |
| `AML.T0084.001` Tool Definitions (Discover AI Agent Configuration) | applies | low | 16 | R-0023 |
| `AML.T0034` Cost Harvesting | applies | medium | 12 | R-0206 |
| `AML.T0034.000` Excessive Queries (Cost Harvesting) | applies | medium | 12 | R-0206 |
| `AML.T0034.001` Resource-Intensive Queries (Cost Harvesting) | applies | medium | 12 | R-0206 |
| `AML.T0085.003` System Instructions (Data from AI Services) | applies | medium | 12 | R-0022 |
| `AML.T0006.002` Scan for Exposed AI Infrastructure (Active Scanning) | applies | low | 8 | R-0700 |
| `AML.T0133` Discover AI Agent Runtime Capabilities | applies | low | 8 | R-0023 |
| `AML.T0048.000` Financial Harm (External Harms) | undetermined | critical | 60 | R-0005 |
| `AML.T0050` Command and Scripting Interpreter | undetermined | critical | 60 | R-0001, R-0002 |
| `AML.T0086` Exfiltration via AI Agent Tool Invocation | undetermined | critical | 60 | R-0004 |
| `AML.T0102` Generate Malicious Commands | undetermined | critical | 60 | R-0001 |
| `AML.T0011` User Execution | undetermined | high | 48 | R-0033 |
| `AML.T0011.002` Poisoned AI Agent Tool (User Execution) | undetermined | high | 48 | R-0030 |
| `AML.T0052` Phishing | undetermined | high | 48 | R-0006 |
| `AML.T0052.000` Spearphishing via Social Engineering LLM (Phishing) | undetermined | high | 48 | R-0006 |
| `AML.T0055` Unsecured Credentials | undetermined | high | 48 | R-0013 |
| `AML.T0080` AI Agent Context Poisoning | undetermined | high | 48 | R-0014 |
| `AML.T0080.000` Memory (AI Agent Context Poisoning) | undetermined | high | 48 | R-0014 |
| `AML.T0091` Use Alternate Authentication Material | undetermined | high | 48 | R-0012 |
| `AML.T0091.000` Application Access Token (Use Alternate Authentication Material) | undetermined | high | 48 | R-0012 |
| `AML.T0101` Data Destruction via AI Agent Tool Invocation | undetermined | high | 48 | R-0003 |
| `AML.T0136` Exfiltration via AI User Interface | undetermined | high | 48 | R-0204 |
| `AML.T0138` Indicator Removal | undetermined | high | 48 | R-0003 |
| `AML.T0142` Event Triggered Execution | undetermined | high | 48 | R-0015 |
| `AML.T0053` AI Agent Tool Invocation | undetermined | critical | 40 | R-0001, R-0002, R-0003, R-0004, R-0005 |
| `AML.T0036` Data from Information Repositories | undetermined | medium | 36 | R-0009 |
| `AML.T0037` Data from Local System | undetermined | medium | 36 | R-0008 |
| `AML.T0073` Impersonation | undetermined | medium | 36 | R-0029 |
| `AML.T0122` Exploitation of Remote Services | undetermined | medium | 36 | R-0010 |
| `AML.T0126` Automated Collection | undetermined | medium | 36 | R-0007 |
| `AML.T0130` AI Agent Response Biasing | undetermined | medium | 36 | R-0034 |
| `AML.T0131` Crafted AI Assistant Links | undetermined | medium | 36 | R-0202 |
| `AML.T0011.003` Malicious Link (User Execution) | undetermined | high | 32 | R-0033 |
| `AML.T0051.002` Triggered (LLM Prompt Injection) | undetermined | high | 32 | R-0026 |
| `AML.T0077` LLM Response Rendering | undetermined | high | 32 | R-0033 |
| `AML.T0081` Modify AI Agent Configuration | undetermined | high | 32 | R-0015 |
| `AML.T0083` Credentials from AI Agent Configuration | undetermined | high | 32 | R-0013 |
| `AML.T0085` Data from AI Services | undetermined | high | 32 | R-0007, R-0204 |
| `AML.T0085.002` Conversation Context and Memory (Data from AI Services) | undetermined | high | 32 | R-0014, R-0036 |
| `AML.T0090` OS Credential Dumping | undetermined | high | 32 | R-0016 |
| `AML.T0094` Delay Execution of LLM Instructions | undetermined | high | 32 | R-0014, R-0026 |
| `AML.T0098` AI Agent Tool Credential Harvesting | undetermined | high | 32 | R-0012 |
| `AML.T0100` AI Agent Clickbait | undetermined | high | 32 | R-0028 |
| `AML.T0108` AI Agent | undetermined | high | 32 | R-0011 |
| `AML.T0112` Machine Compromise | undetermined | high | 32 | R-0016 |
| `AML.T0112.000` Local AI Agent (Machine Compromise) | undetermined | high | 32 | R-0016 |
| `AML.T0113` Steal Web Session Cookie | undetermined | high | 32 | R-0028 |
| `AML.T0060` Publish Hallucinated Entities | undetermined | medium | 24 | R-0200 |
| `AML.T0061` LLM Prompt Self-Replication | undetermined | medium | 24 | R-0035 |
| `AML.T0062` Discover LLM Hallucinations | undetermined | medium | 24 | R-0200 |
| `AML.T0067` LLM Trusted Output Components Manipulation | undetermined | medium | 24 | R-0034 |
| `AML.T0067.000` Citations (LLM Trusted Output Components Manipulation) | undetermined | medium | 24 | R-0034 |
| `AML.T0075` Enterprise Resource Discovery | undetermined | low | 24 | R-0017 |
| `AML.T0078` Drive-by Compromise | undetermined | medium | 24 | R-0027 |
| `AML.T0080.001` Thread (AI Agent Context Poisoning) | undetermined | medium | 24 | R-0036 |
| `AML.T0085.001` AI Agent Tools (Data from AI Services) | undetermined | medium | 24 | R-0007 |
| `AML.T0089` Enterprise Environment Discovery | undetermined | low | 24 | R-0017 |
| `AML.T0092` Manipulate User LLM Chat History | undetermined | medium | 24 | R-0036 |
| `AML.T0093` Prompt Infiltration via Public-Facing Application | undetermined | low | 24 | R-0025 |
| `AML.T0143` LLM Prompt Propagation | undetermined | medium | 24 | R-0035 |
| `AML.T0006.003` Probe AI Agent Trigger Channels (Active Scanning) | undetermined | low | 16 | R-0025 |
| `AML.T0007` Discover AI Artifacts | undetermined | low | 16 | R-0017 |
| `AML.T0084.002` Activation Triggers (Discover AI Agent Configuration) | undetermined | low | 16 | R-0025 |
| `AML.T0084.003` Call Chains (Discover AI Agent Configuration) | undetermined | low | 16 | R-0017 |
| `AML.T0110.002` Runtime Response (AI Agent Tool Poisoning) | undetermined | high | 16 | R-0030 |
| `AML.T0145` Poison AI Agent Learning Environment | undetermined | high | 16 | R-0032 |
| `AML.T0034.002` Agentic Resource Consumption (Cost Harvesting) | undetermined | medium | 12 | R-0019 |
| `AML.T0134` AI Targeted Cloaking | undetermined | medium | 12 | R-0027 |
| `AML.T0006.000` Enumerate Hosted AI Resources (Active Scanning) | undetermined | low | 8 | R-0702 |
| `AML.T0006.001` Query Platform Metadata APIs (Active Scanning) | undetermined | low | 8 | R-0702 |
| `AML.T0046` Spamming AI System with Chaff Data | undetermined | low | 8 | R-0018 |

Open questions: `accepts_prompt_in_link`, `activation_triggers`, `autonomy`, `can_change_own_configuration`, `capabilities`, `credential_access`, `credentials_in_configuration`, `data_sensitivity`, `handles_personal_data`, `has_persistent_memory`, `hosting`, `keeps_conversation_history`, `model:ra5-model.learns_from_production_data`, `output_handling`, `tool:ra5-plugin.capabilities`, `tool:ra5-plugin.supplier`

Other assets in this case:

- `ra5-model` Downloaded open model: score 420 (high), potential 452 (high), 13 applying and 20 undetermined techniques; questions: `data_sensitivity`, `inference_api_exposure`, `internet_exposed`, `returns_confidence_scores`
- `ra5-plugin` Website plugin: score 0 (none), potential 500 (critical), 0 applying and 12 undetermined techniques; questions: `data_sensitivity`, `capabilities`, `requires_human_approval`, `sandboxed`, `supplier`

## 9. Sign-off

I approve rule set aegis-core `1.0.0` with fingerprint `cf0b5f70433df4d2239945470f4e222d0aec3516d3b756deafc4c5a72be0b628` for release.

Name: ______________________  Date: ______________

The owner may answer in the conversation instead; the orchestrator records it in `rules/signoff.yaml`.

### Owner questions raised by the Curator

1. **Severity scale.** Critical is used only where an outsider's content leads straight to commands, payments or data leaving with nobody approving (R-0001, R-0004, R-0005). Agree?
2. **Parent and sub-technique scored twice.** Rules name a parent technique together with its sub-technique when both describe the situation (for example LLM Prompt Injection and its Indirect sub-technique). Both are scored, which raises totals. Alternative: name only the sub-technique and list parents as covered through their subs (needs an ADR 0008 coverage change).
3. **Answers added to the reference agents.** The handoff lists facts from ADR 0009 only. The Curator answered the new questions for RA-1 to RA-4 (and the pipeline and platform facts for RA-4) and left RA-5 sparse on purpose. Accept?
4. **Untrusted reach.** Agent rules treat content as untrusted when the agent says so, when it takes input from outsiders, email, web pages, files or code repositories, when it uses an agent that reads untrusted content, or when it uses a knowledge base filled from outside sources. This is why the payments agent (RA-4) is critical although it answers "reads untrusted content: no".

