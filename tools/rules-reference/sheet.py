"""Writes docs/methodology/review-sheets/rules-1.0.0.md from the bundle and the curator.py state (D3 format)."""
import pickle, sys, os, yaml
R, ST = sys.argv[1], sys.argv[2]
os.chdir(R)
ld = lambda p: yaml.safe_load(open(p, encoding='utf-8'))
s = pickle.load(open(ST, 'rb'))
rules, files, results, FP, used, TAC, MITS = s['rules'], s['files'], s['results'], s['FP'], s['used'], s['tacs'], s['mits']
atlas = ld('data/atlas/ATLAS-2026.10.yaml'); T = atlas['techniques']; TA = atlas['tactics']; M = atlas['mitigations']
voc = ld('rules/vocabulary.yaml'); A = voc['attributes']; cov = ld('rules/coverage.yaml')['not_decidable']; idc = ld('data/atlas/id-changes.yaml')
TL = {k: v['label'] for k, v in voc['asset_types'].items()}
order = sorted(TA, key=lambda t: min([i for i, x in enumerate(atlas['relationships']['ATLAS-matrix']['sequences']) if x['target'] == t]))
def vals(a):
    v = A[a].get('values'); return voc['value_sets'][v] if isinstance(v, str) else (v or {})
def vl(a, x):
    if isinstance(x, bool): return 'yes' if x else 'no'
    return f"*{vals(a)[x]['label']}* (`{x}`)"
REL = dict(uses='uses', provides='provides', trained_on='is trained on', built_from='is built from', produces='produces',
           consumes='consumes', runs_on='runs on', stored_in='is stored in')
def aloud(c, ind=0, subj='it'):
    p = '   ' * ind
    if 'all' in c or 'any' in c:
        k = 'all' if 'all' in c else 'any'
        head = 'all of these are true:' if k == 'all' else 'at least one of these is true:'
        lines = [head]
        for i, x in enumerate(c[k], 1):
            sub = aloud(x, ind + 1, subj)
            lines.append(f"{p}   {i}. {sub[0]}"); lines += sub[1:]
        return lines
    if 'not' in c:
        sub = aloud(c['not'], ind, subj); sub[0] = 'it is **not** the case that ' + sub[0]; return sub
    if 'linked' in c:
        L = c['linked']; base = f"{subj} {REL[L['rel']]} a linked {TL[L['type']]}"
        if 'where' not in L: return [base + ' (any such link counts)']
        sub = aloud(L['where'], ind, 'that ' + TL[L['type']]); sub[0] = base + ' for which ' + sub[0]; return sub
    a = c['attr']; op = [o for o in c if o != 'attr'][0]; v = c[op]; lab = f"**{A[a]['label']}** (`{a}`)"
    if op == 'is': return [f"{lab} is {vl(a, v)}"]
    if op == 'in': return [f"{lab} is one of " + ', '.join(vl(a, x) for x in v)]
    if op == 'contains': return [f"{lab} includes {vl(a, v)}"]
    if op == 'contains_any': return [f"{lab} includes at least one of " + ', '.join(vl(a, x) for x in v)]
    if op == 'contains_all': return [f"{lab} includes all of " + ', '.join(vl(a, x) for x in v)]
    return [f"{lab} is {'answered' if v else 'not answered'}"]
def attrs_in(c, pre=''):
    if 'all' in c or 'any' in c: return [y for x in c.get('all', c.get('any')) for y in attrs_in(x, pre)]
    if 'not' in c: return attrs_in(c['not'], pre)
    if 'linked' in c: return attrs_in(c['linked'].get('where', {'all': []}), 'linked ' + c['linked']['type'] + ': ') if 'where' in c['linked'] else []
    return [pre + c['attr']]
SEVWHY = {
 'critical': 'Content an attacker controls can lead straight to commands, payments or data leaving, with no person in between.',
 'high': 'A direct path to compromise, data loss or tampering with a model or data used in production, needing little more from the attacker.',
 'medium': 'A real exposure that needs more attacker effort, insider access or a further step before serious harm.',
 'low': 'Mainly helps an attacker find or understand the system; little direct harm on its own.',
 'info': 'Context only.'}
tn = lambda t: f"`{t}` {T[t]['name']}" + (f" ({T[t.rsplit('.',1)[0]]['name']})" if t.count('.') == 2 else '')
o = []; w = o.append
nrules = len(rules)
w('# Review sheet: rule set aegis-core 1.0.0\n')
w('## 1. Header\n')
w('| Item | Value |\n|---|---|')
for k, v in [('Rule set', '`aegis-core` version `1.0.0`'), ('Bundle fingerprint', f'`{FP}`'), ('ATLAS release', '2026.10 (format 6.1.0)'),
             ('Vocabulary version', '1'), ('Date', '2026-11-17'), ('Curator', 'Curator agent, WP 1.2 (Opus 5.5)'), ('Status', '**Unsigned.** Awaiting the product owner')]:
    w(f'| {k} | {v} |')
w(f"""
**Summary.** First complete rule set. {nrules} rules map the nine asset types to {len(used)} of the 221 ATLAS 2026.10 techniques and sub-techniques; the other {len(cov)} are listed in section 5 as not decidable from asset facts, nearly all because they describe what an attacker does on their own side. Rules centre on how untrusted content reaches an AI system and what that system can then do (run commands, change data, send messages, move money), followed by supply-chain risks for models, datasets, tools, MCP servers, pipelines and ML platforms, and exposure to outsiders. The vocabulary adds 15 attributes to the 33 reserved in ADR 0009. The ID-change map is re-checked and unchanged apart from one note.

**Fingerprint caveat.** The fingerprint above was computed by the Curator's own script, following ADR 0008 byte for byte. It is final only when `aegis-cli rules fingerprint` prints the same value. If they differ, the CLI value is the one to sign. Any edit to a bundle file, including this sheet's suggested fixes, changes it.

**How severity was chosen** (ADR 0017 weights in brackets):

| Severity | Used when |
|---|---|""")
for k, v in [('critical (5)', SEVWHY['critical']), ('high (4)', SEVWHY['high']), ('medium (3)', SEVWHY['medium']), ('low (2)', SEVWHY['low'])]:
    w(f'| {k} | {v} |')
w('\n`info` is not used in 1.0.0.\n')
w('## 2. What changed\n\nFirst version.\n')
w('## 3. Numbers\n')
w(f'| Count | Value |\n|---|---|\n| Active rules | {nrules} |\n| Retired rules | 0 |\n| Techniques and sub-techniques covered by a rule | {len(used)} |\n| Listed as not decidable | {len(cov)} |\n| Total in ATLAS 2026.10 | 221 |\n| Covered plus not decidable | {len(used) + len(cov)} |\n| Vocabulary attributes | {len(A)} (33 reserved in ADR 0009, 15 added) |\n')
w('Coverage by tactic. A technique listed under several tactics is counted under each, so the rows add up to more than 221.\n')
w('| Tactic | Techniques | Covered | Not decidable | Rules |\n|---|---|---|---|---|')
for ta in order:
    ts = [t for t in T if ta in TAC[t]]
    rs = sorted({r for r, x in rules.items() if any(ta in TAC[t] for t in x['techniques'])})
    w(f"| `{ta}` {TA[ta]['name']} | {len(ts)} | {sum(t in used for t in ts)} | {sum(t in cov for t in ts)} | {', '.join(rs) or '-'} |")
w('\nA technique and its parent are often found together by one rule (for example AML.T0051 and AML.T0051.001). Both then appear in the profile and both are scored. See owner question 2 at the end.\n')
w('## 4. Rules\n')
w('Each block: asset types; the condition read aloud; techniques with ATLAS name, maturity and tactics; severity; the rationale exactly as customers see it; references; the Curator source note. A fact that is not answered makes its test *unknown*; the rule is then **undetermined** unless the other tests already decide it, and the customer is asked the question for that fact (owner decision 1).\n')
TITLES = {'agents': 'AI agents', 'applications': 'AI applications', 'inputs-and-outputs': 'Agents and applications: reach and output',
          'models': 'Models', 'data-and-knowledge': 'Datasets and knowledge bases', 'mcp-and-tools': 'MCP servers and tools',
          'supply-chain': 'Pipelines and ML platforms', 'exposure': 'Internet exposure'}
for f, ids in sorted(files.items(), key=lambda kv: min(kv[1])):
    key = f.split('/')[-1][:-5]; w(f'### {TITLES[key]} (`{f}`)\n')
    for rid in sorted(ids):
        r = rules[rid]
        w(f"#### {rid}: {r['title']}\n")
        w(f"**Checked for:** {', '.join(TL[t] for t in r['applies_to'])}.\n")
        w('**Condition:** ' + '\n'.join(aloud(r['when'])) + '\n')
        fs = sorted(set(attrs_in(r['when']))); ec = 'effective_capabilities' in fs
        w('**Facts tested:** ' + ', '.join(f'`{x}`' for x in fs) + ('. "Capabilities including connected tools" is worked out from the agent\'s own `capabilities` and those of its linked tools and MCP servers; an unanswered one among them can leave it unknown.' if ec else '.') + '\n')
        w('**Techniques:**\n')
        for t in r['techniques']:
            w(f"- {tn(t)}, {T[t]['maturity']}; " + ', '.join(TA[x]['name'] for x in TAC[t]))
        w(f"\n**Severity:** {r['severity']}. {SEVWHY[r['severity']]}\n")
        w('**Rationale (shown to customers):** ' + ' '.join(r['rationale'].split()) + '\n')
        w('**References:** ' + '; '.join(f"`{x['atlas']}` {(T.get(x['atlas']) or M.get(x['atlas']) or {}).get('name', '')}" if 'atlas' in x else f"[{x['title']}]({x['url']})" for x in r['references']) + '\n')
        w('**Source note:** ' + ' '.join(str(r.get('notes', '')).split()) + '\n')
        w('Approve / reject: ______\n')
w('## 5. Not decidable\n')
w('Grouped by the first tactic ATLAS lists for each technique.\n')
for ta in order:
    ts = sorted(t for t in cov if TAC[t][0] == ta)
    if not ts: continue
    w(f"### {TA[ta]['name']}\n\n| Technique | Reason |\n|---|---|")
    for t in ts: w(f"| {tn(t)} | {cov[t]} |")
    w('')
w('## 6. Vocabulary\n')
w('Version 1. Nine asset types and the link set exactly as ADR 0016 and handoff A3 item 3. Attributes marked **new** are added by the Curator; the others are reserved names from ADR 0009 with their type and asset types unchanged. One value is added to a reserved attribute: `origins` gets `public_repository`.\n')
NEW = {'activation_triggers', 'credentials_in_configuration', 'keeps_conversation_history', 'accepts_prompt_in_link', 'security_decisions',
       'processes_physical_world_input', 'may_contain_secrets', 'change_access', 'processes_external_artifacts', 'dependencies_pinned',
       'holds_deployment_credentials', 'platform_kind', 'publish_access', 'read_access', 'artifacts_checked_before_use'}
w('| Attribute | Type | Asset types | Allowed values | Question shown to customers |\n|---|---|---|---|---|')
for n, a in A.items():
    v = ', '.join(f"`{k}` {x['label']}" for k, x in vals(n).items()) if a['type'] in ('enum', 'set') else ('yes / no' if a['type'] == 'bool' else '')
    ap = 'all nine' if len(a['applies_to']) == 9 else ', '.join(a['applies_to'])
    q = a.get('question', '*(worked out by AEGIS, never asked)*')
    w(f"| `{n}`{' **new**' if n in NEW else ''} | {a['type']} | {ap} | {v} | {q} |")
w('\n## 7. ID-change map\n')
w('Re-checked on 2026-11-17: each `from` is absent from ATLAS-2026.10.yaml, each `to` is present with the name its source quotes, and each source sentence was found in the upstream CHANGELOG.md (2026.07 and 2026.10 entries). No entry changed except the note on `AML.T0024.002`.\n')
w('| From | To | Release | Source | Note |\n|---|---|---|---|---|')
for c in idc['changes']:
    to = ', '.join(f"`{x}` {T[x]['name']}" for x in c['to']) or 'removed, no successor'
    w(f"| `{c['from']}` | {to} | {c['release']} | {c['source']} | {c['note']} |")
w('\n## 8. Reference agents\n')
w('Computed by the Curator\'s reference script with the semantics of handoff A6, A7 and ADR 0017 (phase 1: no controls, so residual equals inherent). The engine\'s golden snapshots are the authority; they must agree with `expected.yaml` in each case folder. Score per technique = severity weight x maturity weight x data sensitivity weight. Facts marked "Curator added" are answers to new vocabulary questions that the handoff did not list.\n')
NAMES = {}
for case in sorted(results):
    inp = ld(f'rules/reference-agents/{case}/input.yaml')
    for a in inp['assets']: NAMES[a['id']] = a['name']
    focus = [x for x in results[case] if x['asset'].endswith('-agent')][0]
    w(f"### {case}: {NAMES[focus['asset']]} (`{focus['asset']}`)\n")
    w(f"Score **{focus['score']}**, rating **{focus['rating']}**; up to **{focus['potential']}** more if open questions are answered unfavourably (potential rating {focus['potential_rating']}). Data sensitivity: {focus['data_sensitivity']}.\n")
    if focus['effective_capabilities'] and focus['effective_capabilities'] != 'missing':
        ec = focus['effective_capabilities']
        w('Capabilities including connected tools: present ' + (', '.join(k for k, v in ec.items() if v == 'present') or 'none') +
          '; unknown ' + (', '.join(k for k, v in ec.items() if v == 'unknown') or 'none') + '.\n')
    w('| Technique | Status | Severity | Score | Rules |\n|---|---|---|---|---|')
    for t in sorted(focus['techniques'], key=lambda t: (t['status'] != 'applies', -t['score'], t['technique'])):
        w(f"| {tn(t['technique'])} | {t['status']} | {t['severity']} | {t['score']} | {', '.join(t['rules'])} |")
    w('\nOpen questions: ' + (', '.join(f'`{q}`' for q in focus['questions']) or 'none') + '\n')
    w('Other assets in this case:\n')
    for x in results[case]:
        if x is focus: continue
        w(f"- `{x['asset']}` {NAMES[x['asset']]}: score {x['score']} ({x['rating']}), potential {x['potential']} ({x['potential_rating']}), "
          f"{sum(t['status'] == 'applies' for t in x['techniques'])} applying and {sum(t['status'] != 'applies' for t in x['techniques'])} undetermined techniques; questions: {', '.join(f'`{q}`' for q in x['questions']) or 'none'}")
    w('')
w("""## 9. Sign-off

I approve rule set aegis-core `1.0.0` with fingerprint `""" + FP + """` for release.

Name: ______________________  Date: ______________

The owner may answer in the conversation instead; the orchestrator records it in `rules/signoff.yaml`.

### Owner questions raised by the Curator

1. **Severity scale.** Critical is used only where an outsider's content leads straight to commands, payments or data leaving with nobody approving (R-0001, R-0004, R-0005). Agree?
2. **Parent and sub-technique scored twice.** Rules name a parent technique together with its sub-technique when both describe the situation (for example LLM Prompt Injection and its Indirect sub-technique). Both are scored, which raises totals. Alternative: name only the sub-technique and list parents as covered through their subs (needs an ADR 0008 coverage change).
3. **Answers added to the reference agents.** The handoff lists facts from ADR 0009 only. The Curator answered the new questions for RA-1 to RA-4 (and the pipeline and platform facts for RA-4) and left RA-5 sparse on purpose. Accept?
4. **Untrusted reach.** Agent rules treat content as untrusted when the agent says so, when it takes input from outsiders, email, web pages, files or code repositories, when it uses an agent that reads untrusted content, or when it uses a knowledge base filled from outside sources. This is why the payments agent (RA-4) is critical although it answers "reads untrusted content: no".
""")
os.makedirs('docs/methodology/review-sheets', exist_ok=True)
open('docs/methodology/review-sheets/rules-1.0.0.md', 'w', encoding='utf-8', newline='\n').write('\n'.join(o) + '\n')
print('written', len(o))
