# AEGIS market research, November 2026

Research date: 18 November 2026. Every fact has a source and the date of that source. Text marked **Judgement** is my own view and is not backed by a source. "Not found" means I looked and could not verify it. Most funding and price figures come from trade press or aggregators, not vendor filings. Check them before quoting them externally.

## Summary (10 lines)

1. The big security vendors have bought most early AI-security startups (Protect AI, Lakera, Prompt Security, Pangea, CalypsoAI, Invariant Labs, Promptfoo). AI security is now sold as a module of large platforms.
2. Agent security is the fastest-funded segment in 2026: Zenity $125M Series C (Aug), AIR $50M seed (Sep), plus several MCP-gateway seed rounds of $8M to $11M.
3. Almost all of these vendors sell to enterprises through sales teams, with no public price. Public prices exist only at the edges: Microsoft Agent 365 at $15 per user per month, and small EU AI Act governance tools at roughly €39 to €2,290 per month.
4. Several vendors already claim MITRE ATLAS alignment (HiddenLayer, Mindgard, Cisco AI Defense, Zenity). I found none that maps a customer's declared asset facts to ATLAS with deterministic, explainable rules. That niche looks open but narrow.
5. EU AI Act: the Digital Omnibus has been in force since 27 July 2026. High-risk Annex III duties moved to 2 Dec 2027, Annex I to 2 Aug 2028. Article 50 transparency has applied since 2 Aug 2026.
6. Other purchase triggers: AI sections in vendor questionnaires (SIG, CSA AI-CAIQ), AI exclusions and agent questions in insurance renewals, and public agent incidents.
7. Demand signals are strong but come mostly from enterprises. 80% of firms in one survey saw agents take unintended actions, and only 21% of organisations have agent governance in place.
8. Survey data on how widely ATLAS is known: not found. MITRE says over 100 organisations collaborate on ATLAS. It releases monthly (v2026.10 on 28 Oct 2026).
9. **Judgement:** AEGIS can win as the cheap, explainable "AI threat register and evidence pack" for SMBs that need an answer for auditors, insurers or customers. It loses badly on runtime blocking, automatic discovery and brand trust.
10. **Judgement:** Start with SaaS companies of 50 to 500 staff that ship agents and face enterprise security questionnaires. Test $300 to $1,500 per month and lead with a free one-page ATLAS threat profile.

> Note on product state (corrected by the orchestrator, 18 Nov 2026; the handbook was out of date): phase 1 of 9 is built and passed its security gate: rules engine (97 signed rules), multi-tenant API, CLI and threat profiles. Web screens, controls, reports, discovery and the rest are planned. Comparisons with rivals' planned features still compare plans with shipping products.

## 1. Competitors and adjacent products

### 1a. Acquisitions (consolidation, 2025–2026)

| Target | Acquirer | What it did | Deal | Source (date) |
|---|---|---|---|---|
| Protect AI | Palo Alto Networks | Model scanning, posture, red teaming, runtime; now part of Prisma AIRS | Closed 22 Jul 2025; $634.5M per a tracker citing SEC filings | [PANW press release](https://www.paloaltonetworks.com/company/press/2025/palo-alto-networks-completes-acquisition-of-protect-ai) (Jul 2025); [tracker](https://guptadeepak.com/agent-security/deals/) (2026) |
| Lakera | Check Point | Lakera Guard (runtime), Lakera Red (pre-deployment testing) | Announced Sep 2025; price reported between ~$190M and $300M (sources conflict) | [Check Point](https://www.checkpoint.com/fr/press-releases/check-point-acquires-lakera-to-deliver-end-to-end-ai-security-for-enterprises/) (Sep 2025); [ITWeb](https://www.itweb.co.za/article/check-point-pens-300m-ai-security-deal/raYAyqor34OMJ38N) |
| Prompt Security | SentinelOne | GenAI usage visibility, prompt-injection defence, agent controls | Closed 5 Sep 2025; ~$180M cash and stock per 8-K | [SentinelOne](https://www.sentinelone.com/fr/press/sentinelone-to-acquire-prompt-security-to-advance-genai-security/) (Aug 2025); [8-K summary](https://ng.investing.com/news/sec-filings/sentinelone-announces-acquisitions-of-prompt-security-and-observo-with-equity-issuance-93CH-2096001) |
| Pangea | CrowdStrike | AI guardrails | Closed 26 Sep 2025, $222.7M | [tracker](https://guptadeepak.com/agent-security/deals/) (2026) |
| CalypsoAI | F5 | AI runtime security | Closed 26 Sep 2025, $145.2M | same tracker |
| Invariant Labs | Snyk | Agent/MCP security research and tooling | Jun 2025, undisclosed | same tracker |
| Promptfoo | OpenAI | Open-source LLM red-teaming/evals | Announced 9 Mar 2026; price not confirmed | [OpenAI](https://openai.com/index/openai-to-acquire-promptfoo/) (Mar 2026) |

### 1b. Independent and platform vendors by category

| Vendor / product | Category | What it does | Buyer & size | Public price | Funding | Overlap / difference vs AEGIS |
|---|---|---|---|---|---|---|
| Zenity | Agent security & governance | Discovery, posture and runtime for enterprise agents (Copilot, low-code); ATLAS contributor | Enterprise CISO | Not found | $125M Series C, 3 Aug 2026 ([SiliconANGLE](https://siliconangle.com/2026/08/03/israeli-startup-zenity-bags-125m-funding-build-security-layer-ai-agents/)) | Strong overlap on agent inventory and risk. Has automatic discovery and runtime, AEGIS does not. Zenity [blogs on ATLAS](https://zenity.io/blog/mitre-atlas-ai-security) |
| Noma Security | AI-SPM + runtime | AI discovery, posture, red teaming, runtime | Enterprise | Not found | $100M Series B, Jul 2025, $132M total ([SecurityWeek](https://www.securityweek.com/noma-security-raises-100-million-for-ai-security-platform/)) | Same "inventory → risk" story, with automatic discovery and runtime |
| AIR Security | Agent firewall | Inline blocking of malicious instructions and tools; inventories skills, plugins and MCP servers | Enterprise | Not found | $50M seed, 1 Sep 2026 ([SecurityWeek](https://www.securityweek.com/ai-agent-firewall-startup-air-security-emerges-from-stealth-with-50-million/)) | Runtime. AEGIS has none |
| Runlayer, Helmet, Ultra, Manifold | MCP gateways / agent runtime | Proxy or monitor between agents and MCP servers | Engineering + security | Not found | $11M ([TechCrunch](https://techcrunch.com/2025/11/17/mcp-ai-agent-security-startup-runlayer-launches-with-8-unicorns-11m-from-khoslas-keith-rabois-and-felicis), Nov 2025); $9M ([SecurityWeek](https://www.securityweek.com/helmet-security-emerges-from-stealth-mode-with-9-million-in-funding/amp/)); $10M ([FinTech Global](https://fintech.global/2026/10/22/ultra-security-raises-10m-as-ai-agents-outrun-defences/), Oct 2026); $8M ([FinTech Global](https://fintech.global/2026/03/19/manifold-raises-8m-seed-round-to-secure-ai-agents-at-runtime/), Mar 2026) | Complementary. They enforce at runtime; AEGIS tells you which threats apply and why |
| Wiz AI-SPM | AI-SPM inside CNAPP | Inventories models, SDKs and MCP connections in the cloud; attack paths | Cloud security teams, mid-to-large | Not found | Wiz acquisition by Google reported; status not verified here ([Wiz academy](https://www.wiz.io/academy/ai-security/what-is-ai-security-posture-management-ai-spm)) | Automatic cloud discovery. No ATLAS rule trail found |
| Microsoft Defender for Cloud AI-SPM + Agent 365 | Platform | AI-BOM and posture for Azure OpenAI/AML/Bedrock. Agent 365 is a registry for Microsoft and non-Microsoft agents | Microsoft 365/Azure shops, any size | Agent 365 $15/user/month; in M365 E7 at $99 ([Microsoft](https://www.microsoft.com/en-us/microsoft-agent-365), Nov 2026) | n/a | **Biggest SMB threat (judgement)**: bundled and already bought. AI alerts use ATT&CK tactics, not ATLAS ([MS Learn](https://learn.microsoft.com/en-us/azure/defender-for-cloud/alerts-ai-workloads)) |
| Cisco AI Defense + `cisco-aibom` | AI-BOM / runtime | Open-source AI-BOM CLI (models, agents, MCP tools); taxonomy with an ATLAS mapping column | Enterprise, Cisco shops | CLI free ([PyPI](https://pypi.org/project/cisco-aibom/0.4.0/)) | n/a | The free AI-BOM competes with AEGIS's planned discovery. The taxonomy maps to ATLAS ([Cisco](https://bxin.cisco.com/site/us/en/learn/topics/artificial-intelligence/ai-safety-security-taxonomy.html)) |
| Snyk AI-BOM / Evo | AI-BOM / AI-SPM | Finds AI usage in code repos | Dev teams | Experimental CLI ([Snyk Labs](https://labs.snyk.io/resources/aibom-cli-snyk/)) | n/a | Overlaps the planned GitHub discovery |
| HiddenLayer | Model security | Model scanning, detection; product matrix by ATLAS attack | Enterprise | Not found | Not verified | ATLAS-aligned since founding ([HiddenLayer](https://www.hiddenlayer.com/insight/mitre-atlas-at-crossroads-of-cybersecurity-and-artificial-intelligence)) |
| Mindgard | Red teaming | Automated AI red teaming; "MITRE ATLAS Adviser" maps attack library to ATLAS (9 Dec 2025) | Enterprise | No free tier, quote only ([aggregator](https://ethicalhacking.ai/pricing/mindgard-ai-security-pricing)) | Not verified | Closest ATLAS-native rival, but from testing, not inventory ([Mindgard](https://mindgard.ai/resources/introducing-mindgard-mitre-atlas-adviser)) |
| garak, PyRIT, promptfoo, Giskard | Red teaming (open source / freemium) | LLM probing and evaluation | Engineers | Free / OSS; Giskard enterprise on request ([aggregator](https://www.costbench.com/software/ai-evaluation/giskard/)) | Promptfoo now OpenAI | Input sources for AEGIS's planned import. These tools work alongside AEGIS rather than against it |
| Vanta, Drata | GRC with ISO 42001 / AI modules | Control automation, trust centre, AI governance add-ons | SMB to mid-market compliance leads | Not published. Estimates $10K–$100K+/yr ([aggregator](https://www.knowlee.ai/blog/tools/vanta-pricing-2026)) | Not checked | **Judgement:** they own the SMB compliance buyer. Their AI content is control checklists, not threat mapping |
| Credo AI, Holistic AI, OneTrust, Modulos, Trustible | AI governance | AI inventory, risk and policy workflows for EU AI Act / ISO 42001 / NIST | Enterprise (Modulos has a free starter plan) | Sales-led; Modulos free tier ([Modulos](https://www.modulos.ai/?p=21101)) | Trustible $4.6M seed, Jun 2025 ([Arlington EDO](https://www.arlingtoneconomicdevelopment.com/News-Resources/Blog/Arlington-Startup-Trustible-Raises-4.6-Million-to-Lead-in-AI-Governance)) | Governance, not attack techniques |
| EuroAIGuard, SetAIComply, Govern365, Adeptiv | SMB AI Act tools | Self-serve AI Act/ISO 42001 registers | SMB | €490–€2,290/mo; $39–$349/mo; $299/mo; from $899/mo ([GetApp](https://www.getapp.com/all-software/a/euroaiguard/), [GetApp](https://www.getapp.com/all-software/a/setaicomply/), [Capterra](https://www.capterra.com/p/10046864/Govern365/), [SaaSWorthy](https://www.saasworthy.com/product/adeptiv-ai---ai-governance-sw/pricing)) | Not found | Set the SMB price anchor. No security threat mapping found |

## 2. Buyer in small and mid-sized organisations

| Question | Finding | Source (date) |
|---|---|---|
| Who owns it | Not found: no SMB-specific survey of who buys AI security. **Judgement:** in firms under ~500 staff, the CTO or head of engineering usually decides, a security or compliance lead (often part-time or a vCISO) does the work, and the CEO signs when a customer deal depends on it | n/a |
| Skills gap | 45% of SMBs (10–99 staff) cite insufficient AI security expertise as their biggest barrier | [Sage/IDC via SecurityBrief](https://securitybrief.co.uk/story/smbs-adopt-ai-faster-than-they-secure-it-sage-says) (Mar 2026) |
| Trigger: regulation | Digital Omnibus (Reg. 2026/1744) in OJ 24 Jul 2026, in force 27 Jul. Annex III high-risk → 2 Dec 2027; Annex I → 2 Aug 2028; Art. 50 transparency from 2 Aug 2026; watermarking grace to 2 Dec 2026; SME support extended to small mid-caps | [Lewis Silkin](https://www.lewissilkin.com/insights/2026/07/27/the-digital-omnibus-on-ai-enters-into-force-today) (27 Jul 2026); [Gibson Dunn](https://www.gibsondunn.com/eu-ai-act-omnibus-agreement-postponed-high-risk-deadlines-and-other-key-changes/) (27 May 2026) |
| Trigger: customer questionnaires | SIG added an AI risk domain and references ISO/IEC 42001. CSA's AI-CAIQ adds about 47 AI questions (v1.0.2, Oct 2025). Both from secondary sources | [Rescana](https://www.rescana.com/learn/frameworks/sig-questionnaire/), [GLACIS](https://glacis-landing-4fg.pages.dev/guide-ai-security-questionnaire) (Apr 2026) |
| Trigger: insurance | Verisk/ISO generative-AI exclusion endorsements from Jan 2026. Brokers report AI exclusions spreading. 2026 renewals reportedly ask about specific agent deployments | [Bloomberg Law](https://news.bloomberglaw.com/insurance/insurer-ai-exclusions-spark-policyholder-alarm-on-coverage-gaps); [Insurance Journal](https://amp.insurancejournal.com/news/national/2026/07/22/878480.htm) (22 Jul 2026); [FinTech Global](https://fintech.global/2026/07/28/why-autonomous-ai-could-void-your-cyber-insurance-in-2026/) (28 Jul 2026) |
| Trigger: incidents | See section 3 | |
| Budget signals | AI governance subscriptions estimated at $7.5K–$50K/yr (vendor-authored estimate). SMB AI Act tools list at $39–$2,290/mo. Agent 365 at $15/user/mo. 43% of CISOs in a Gartner survey say controls cost too much for their perceived value (secondary source) | [Elevate](https://elevateconsult.com/insights/iso-42001-certification-cost-breakdown-what-enterprise-ai-teams-pay-in-2026/); GetApp links above; [Microsoft](https://www.microsoft.com/en-us/microsoft-agent-365); [blog on Gartner](https://softwarestrategiesblog.com/2026/11/05/gartner-secure-ai-hype-cycle-2026-testing-agent-security/) (Nov 2026) |

## 3. Demand evidence

### Adoption and concern

| Finding | Source (date) |
|---|---|
| 80% of companies saw agents take unintended actions; 23% saw agents tricked into revealing credentials; n=353 | [SailPoint/Dimensional](https://www.sailpoint.com/press-releases/sailpoint-ai-agent-adoption-report) (28 May 2025) |
| 71% expect to deploy agentic AI within 12 months; only 21% have governance in place (Gartner, via secondary source) | [blog on Gartner](https://softwarestrategiesblog.com/2026/11/05/gartner-secure-ai-hype-cycle-2026-testing-agent-security/) (Nov 2026) |
| Gartner predicts over 40% of agentic AI projects cancelled by end-2027, partly for "inadequate risk controls" | [Gartner](https://www.gartner.com/en/newsroom/press-releases/2025-06-25-gartner-predicts-over-40-percent-of-agentic-ai-projects-will-be-canceled-by-end-of-2027) (25 Jun 2025) |
| SMB owners: 33% name data security as their biggest AI barrier, up from 23% | [Bluevine](https://www.bluevine.com/blog/small-business-ai-trends-report-2026) (Apr 2026) |
| SMB leaders: 49% name privacy/security as the top barrier to agents (the same report also gives 27%; not resolved) | [Upwork](https://www.upwork.com/resources/state-of-ai-in-smbs) (Q1 2026) |
| OWASP Top 10 for Agentic Applications released 9 Dec 2025 | [OWASP](https://genai.owasp.org/2025/12/09/owasp-top-10-for-agentic-applications-the-benchmark-for-agentic-security-in-the-age-of-autonomous-ai/) |

### Real agent incidents

| Incident | What happened | Source (date) |
|---|---|---|
| EchoLeak, CVE-2025-32711 | Zero-click prompt injection in M365 Copilot exfiltrates context data; CVSS 9.3, patched | [The Hacker News](https://thehackernews.com/2025/06/zero-click-ai-vulnerability-exposes.html) (Jun 2025) |
| GitHub MCP issue injection | Malicious public issue makes an agent leak private repos | [UpGuard](https://upguard.com/blog/mcp-security-incidents) (2026) |
| Supabase/Cursor | Support ticket makes an agent query a production database and leak tokens | same |
| OpenClaw / ClawHavoc | 341 malicious skills out of 2,857 on ClawHub (Koi audit); 21,639 exposed instances (Censys, 31 Jan 2026); CVE-2026-25253 one-click RCE | [eSecurity Planet](https://www.esecurityplanet.com/fr/threats/hundreds-of-malicious-skills-found-in-openclaws-clawhub/); [Antiy](https://www.antiy.net/p/clawhavoc-analysis-of-large-scale-poisoning-campaign-targeting-the-openclaw-skill-market-for-ai-agents/) (2026) |
| GitHub Actions agents | Prompt injection in PR titles and issues hijacks the Claude Code Security Review, Gemini CLI and Copilot agents | [UpGuard](https://www.upguard.com/blog/ai-github-agents-issue-leaked-private-repos) (Apr 2026) |

### MITRE ATLAS recognition

| Finding | Source (date) |
|---|---|
| Monthly releases; v2026.10 (28 Oct 2026): 16 tactics, 129 techniques, 92 sub-techniques, 44 mitigations, 77 case studies | [atlas-data releases](https://github.com/mitre-atlas/atlas-data/releases) (Oct 2026) |
| "Well over 100" government, academic and industry collaborators (MITRE/Microsoft, 2023). The Secure AI project names CrowdStrike, Microsoft, JPMorgan, Citi, HiddenLayer, CSA, FS-ISAC and others | [BusinessWire](https://www.businesswire.com/news/home/20231102909129/en/MITRE-and-Microsoft-Collaborate-to-Address-Generative-AI-Security-Risks) (2023); [MITRE](https://www.mitre.org/news-insights/news-release/mitre-launches-ai-incident-sharing-initiative) (Oct 2024) |
| Secure AI v2 added 45+ techniques and sub-techniques | [CTID](https://ctid.mitre.org/blog/2026/05/06/secure-ai-v2-release) (May 2026) |
| Survey of ATLAS awareness or use among practitioners | **Not found** |

**Judgement:** ATLAS is well known to vendors and large enterprises, which use it as a shared vocabulary. SMB buyers probably know OWASP and the EU AI Act much better. Lead with ATLAS as the evidence behind the product, not as the headline.

## 4. Gaps AEGIS could own, and where it loses

All of this section is **judgement** based on the tables above.

| AEGIS could own | Why |
|---|---|
| Explainable, deterministic asset → ATLAS mapping with the rule behind each finding | No vendor found offers this as its core. Auditors and insurers want reasons they can trace, not a score from a model |
| SMB price and self-serve | Almost every funded rival is sales-led and enterprise-priced |
| Works without discovery connectors or runtime agents | No access to production systems is needed, so security review is short. Fits firms that cannot install a gateway |
| Neutral across vendors and LLMs, with a self-hosted option | Microsoft, Palo Alto and Check Point tie their AI security to their own stacks |
| A single "evidence pack" that answers questionnaire AI sections, insurer agent questions and AI Act/ISO 42001 crosswalks | GRC tools list controls but don't map threats. Security tools find threats but produce little audit evidence |

| AEGIS loses | Why |
|---|---|
| Runtime protection and blocking | Lakera/Check Point, Prompt/SentinelOne, AIR, MCP gateways. AEGIS has none planned |
| Automatic discovery at scale | Wiz, Defender, Noma, Zenity and Cisco find assets themselves. Manual entry is friction and goes stale |
| Bundling | Agent 365 or Defender CSPM already in the licence beats a new vendor for Microsoft-heavy SMBs |
| Trust and certification | A solo builder with no customers, no SOC 2 and no ISO 27001 will fail many procurement checks |
| Compliance workflow breadth | Vanta/Drata own the SMB compliance buyer and can add ATLAS content cheaply |
| Speed of content | ATLAS ships monthly. Keeping 97 signed rules current is ongoing work for one person |
| Product maturity | Phase 1 of 9 (engine, API, CLI; no web screens yet). Rivals ship today |

## 5. Recommendations (all judgement)

**Positioning (one sentence):** "AEGIS tells a small team which known attacks apply to each of its AI agents and why, rule by rule, and turns that into evidence for customers, insurers and auditors."

**Best first buyer:** B2B SaaS companies with roughly 50 to 500 staff that ship AI agents or MCP integrations to enterprise customers and are being asked AI questions in security reviews. Main contact: CTO or head of security. Second segment: EU-based firms preparing for ISO 42001 or the 2 Dec 2027 Annex III date.

**Pricing to test:**

| Tier | Test price | Anchor |
|---|---|---|
| Free | One-page threat profile for up to 3 assets | Modulos free starter |
| Team | $300–$600/month (≤25 assets) | Govern365 $299, EuroAIGuard €490 |
| Business | $1,000–$1,500/month (≤150 assets, crosswalks, evidence export) | EuroAIGuard €990–€2,290, Adeptiv $899+ |
| Self-hosted | Quote, from about $15K/year | Estimates of $7.5K–$50K/yr for governance platforms |

**Three channels to reach the first 10 pilots:**

1. **vCISOs and MSSPs serving SMBs.** One partner brings many clients, and they already fill in questionnaires for those clients. Offer them a partner workspace across several tenants.
2. **The open-source red-teaming and MCP communities** (garak, PyRIT, promptfoo users, MCP server authors). Publish a free CLI or GitHub Action that turns an MCP server or agent config into an ATLAS threat profile, with a link to the SaaS.
3. **ISO 42001 / EU AI Act consultants and certification auditors.** They need evidence templates. Give them a co-branded "AI threat register" export.

**What to show them:**

- A live 10-minute demo: enter one real agent with about 6 facts, get its ATLAS techniques, the rule and reason for each, and the recommended mitigations.
- One filled-in sample of the AI section of SIG or AI-CAIQ produced from the same data.
- A crosswalk page for the same agent: OWASP Agentic Top 10, ISO 42001, EU AI Act article.
- A real incident (EchoLeak or ClawHavoc) traced to the techniques and to the assets in the demo that would be exposed.
- A plain statement of what AEGIS does not do (no runtime blocking) and which tools to pair it with.

## Could not verify

- Final Lakera price ($190M vs $300M) and Promptfoo price or close date.
- Google's completion of the Wiz acquisition.
- Gartner 2026 survey figures (33% of agents in production, 71%/21%, 43%). Seen only in secondary sources.
- Any survey of how widely practitioners know or use MITRE ATLAS.
- Who buys AI security in SMBs: no primary survey found.
- Exact text of insurer agent questionnaires and of the AI sections in SIG/AI-CAIQ (secondary sources only).
- Pricing for Zenity, Noma, AIR, HiddenLayer, Credo AI, Holistic AI, Vanta and Drata AI modules.
