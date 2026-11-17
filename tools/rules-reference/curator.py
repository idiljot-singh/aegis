"""Curator helper for WP 1.2: validates the rule bundle (handoff A3/A4 subset), evaluates the golden cases
with A6/A7 semantics and ADR 0017 scoring, and writes expected.yaml files and the review sheet.
Stand-in until aegis-cli exists; the engine's snapshots are authoritative."""
import glob, hashlib, re, sys, yaml, os
R = sys.argv[1]  # repo root
os.chdir(R)
ld = lambda p: yaml.safe_load(open(p, encoding='utf-8'))
atlas = ld('data/atlas/ATLAS-2026.10.yaml')
voc = ld('rules/vocabulary.yaml'); cov = ld('rules/coverage.yaml'); hdr = ld('rules/ruleset.yaml')
idc = ld('data/atlas/id-changes.yaml')
T = atlas['techniques']; tactics = atlas['tactics']; rels = atlas['relationships']
ALL_IDS = set(T) | set(tactics) | set(atlas['mitigations']) | set(atlas['case-studies'])
parent = {t: x['target'] for t, v in rels.items() for x in v.get('specializes', [])}
order = {x['target']: x['position'] for x in rels['ATLAS-matrix']['sequences']}
def tacs(t):
    a = [x['target'] for x in rels.get(t, {}).get('achieves', [])]
    if not a and t in parent: a = tacs(parent[t])
    return sorted(a, key=lambda x: order[x])
mits = {}
for m, v in rels.items():
    for x in v.get('mitigates', []): mits.setdefault(x['target'], []).append(m)
errs = []
def err(f, r, path, msg): errs.append(f'{f}:{r}:{path}: {msg}')

# ---- vocabulary checks (A3 subset) ----
TYPES = ['agent', 'application', 'model', 'dataset', 'tool', 'mcp_server', 'knowledge_base', 'pipeline', 'ml_platform']
assert sorted(voc['asset_types']) == sorted(TYPES)
LINKS = {(l['from'], l['rel'], t) for l in voc['links'] for t in l['to']}
EXPECT = {('agent','uses',t) for t in ['model','tool','mcp_server','knowledge_base','agent']} | \
  {('application','uses',t) for t in ['model','agent','tool','mcp_server','knowledge_base']} | \
  {('mcp_server','provides','tool'),('model','trained_on','dataset'),('knowledge_base','built_from','dataset'),
   ('pipeline','produces','model'),('pipeline','produces','knowledge_base'),('pipeline','consumes','dataset'),
   ('pipeline','consumes','model'),('pipeline','runs_on','ml_platform'),('model','stored_in','ml_platform'),('dataset','stored_in','ml_platform')}
if LINKS != EXPECT: err('vocabulary', None, 'links', f'{LINKS ^ EXPECT}')
SN = re.compile(r'^[a-z][a-z0-9_]{0,63}$')
A = voc['attributes']
def values(a):
    v = A[a].get('values'); return voc['value_sets'][v] if isinstance(v, str) else v
for n, a in A.items():
    if not SN.match(n): err('vocabulary', None, n, 'name')
    if not (1 <= len(a['label']) <= 80): err('vocabulary', None, n, 'label len')
    if not a.get('derived') and not (1 <= len(a.get('question', '')) <= 300): err('vocabulary', None, n, 'question len')
    if len(a.get('help', '')) > 1000: err('vocabulary', None, n, 'help')
    for t in a['applies_to']:
        if t not in TYPES: err('vocabulary', None, n, 'type')
    if a['type'] in ('enum', 'set'):
        vs = values(n)
        if len(vs) > 64: err('vocabulary', None, n, 'too many values')
        for k, v in vs.items():
            if not SN.match(k) or not (1 <= len(v['label']) <= 80) or not (1 <= len(v['description']) <= 500): err('vocabulary', None, f'{n}.{k}', 'value')
for k, v in voc['asset_types'].items():
    if not (1 <= len(v['label']) <= 80 and 1 <= len(v['description']) <= 500): err('vocabulary', None, k, 'type text')
RESERVED = dict(environment=('enum','all'), hosting=('enum','all'), internet_exposed=('bool','all'), data_sensitivity=('enum','all'),
  handles_personal_data=('bool','all'), supplier=('enum','all'), autonomy=('enum',['agent']), reads_untrusted_input=('bool',['agent','application']),
  input_channels=('set',['agent','application']), output_handling=('set',['agent','application']), capabilities=('set',['agent','tool','mcp_server']),
  effective_capabilities=('set',['agent']), has_persistent_memory=('bool',['agent']), credential_access=('enum',['agent']),
  can_change_own_configuration=('bool',['agent']), audience=('enum',['application']), model_kind=('enum',['model']), weights_source=('enum',['model']),
  artifact_format=('enum',['model']), inference_api_exposure=('enum',['model']), returns_confidence_scores=('bool',['model']),
  learns_from_production_data=('bool',['model']), origins=('set',['dataset']), used_for=('set',['dataset']), provenance_verified=('bool',['dataset']),
  write_access=('enum',['dataset','knowledge_base']), requires_human_approval=('bool',['tool']), sandboxed=('bool',['tool']),
  transport=('enum',['mcp_server']), authentication=('enum',['mcp_server']), tool_definitions_pinned=('bool',['mcp_server']),
  content_sources=('set',['knowledge_base']), retrieval_access_control=('bool',['knowledge_base']))
for n, (ty, ap) in RESERVED.items():
    ap = TYPES if ap == 'all' else ap
    if n not in A or A[n]['type'] != ty or sorted(A[n]['applies_to']) != sorted(ap): err('vocabulary', None, n, 'reserved attribute changed')
assert list(values('data_sensitivity')) == ['public', 'internal', 'confidential', 'restricted']
assert [n for n, a in A.items() if a.get('derived')] == ['effective_capabilities']

# ---- rules (A4 subset) ----
rules = {}; files = {}
for f in sorted(glob.glob('rules/mapping/*.yaml')):
    f = f.replace('\\', '/'); files[f] = []
    for r in ld(f):
        if r['id'] in rules: err(f, r['id'], 'id', 'duplicate')
        rules[r['id']] = r; files[f].append(r['id'])
OPS = {'bool': {'is'}, 'enum': {'is', 'in'}, 'integer': {'is', 'at_least', 'at_most'}, 'set': {'contains', 'contains_any', 'contains_all'}}
def check(f, r, c, types, path, depth, inlinked, cnt):
    cnt[0] += 1
    if depth > 8: err(f, r, path, 'too_deep')
    keys = [k for k in c if k in ('all', 'any', 'not', 'attr', 'linked')]
    if len(keys) != 1: err(f, r, path, 'condition shape'); return
    k = keys[0]
    if k in ('all', 'any'):
        if not 1 <= len(c[k]) <= 64: err(f, r, path, 'condition len')
        for i, x in enumerate(c[k]): check(f, r, x, types, f'{path}.{k}[{i}]', depth + 1, inlinked, cnt)
    elif k == 'not': check(f, r, c['not'], types, path + '.not', depth + 1, inlinked, cnt)
    elif k == 'linked':
        if inlinked: err(f, r, path, 'nested_linked')
        L = c['linked']
        for t in types:
            if (t, L['rel'], L['type']) not in LINKS: err(f, r, path, f'bad_link {t} {L}')
        if 'where' in L: check(f, r, L['where'], [L['type']], path + '.linked.where', depth + 1, True, cnt)
    else:
        a = c['attr']; ops = [o for o in c if o != 'attr']
        if a not in A: err(f, r, path, f'unknown_attribute {a}'); return
        if len(ops) != 1: err(f, r, path, 'operator count'); return
        op = ops[0]; v = c[op]; d = A[a]
        if inlinked and d.get('derived'): err(f, r, path, 'derived_in_linked')
        for t in types:
            if t not in d['applies_to']: err(f, r, path, f'not_applicable {a} {t}')
        if op == 'known': return
        if op not in OPS[d['type']]: err(f, r, path, f'bad_operator {op} {a}'); return
        if d['type'] == 'bool' and not isinstance(v, bool): err(f, r, path, 'bad_value')
        if d['type'] in ('enum', 'set'):
            vs = v if isinstance(v, list) else [v]
            if isinstance(v, list) and (not v or len(set(v)) != len(v)): err(f, r, path, 'bad_value list')
            for x in vs:
                if x not in values(a): err(f, r, path, f'bad_value {x}')
cur = lambda i: i in T
seen = {}
for rid, r in rules.items():
    f = next(k for k, v in files.items() if rid in v)
    if not re.match(r'^R-[0-9]{4}$', rid): err(f, rid, 'id', 'rule_id')
    if not (1 <= len(r['title']) <= 120) or '\n' in r['title']: err(f, rid, 'title', 'title')
    if not (20 <= len(r['rationale'].strip()) <= 1200): err(f, rid, 'rationale', 'rationale')
    if r['severity'] not in ('info', 'low', 'medium', 'high', 'critical'): err(f, rid, 'severity', 'severity')
    if len(set(r['applies_to'])) != len(r['applies_to']): err(f, rid, 'applies_to', 'dup')
    if set(r) - {'id', 'title', 'status', 'applies_to', 'when', 'techniques', 'severity', 'rationale', 'references', 'notes'}: err(f, rid, '', 'unknown_field')
    cnt = [0]; check(f, rid, r['when'], r['applies_to'], 'when', 1, False, cnt)
    if cnt[0] > 64: err(f, rid, 'when', 'too_many_nodes')
    for t in r['techniques']:
        if not cur(t): err(f, rid, 'techniques', f'technique {t}')
    if len(set(r['techniques'])) != len(r['techniques']): err(f, rid, 'techniques', 'dup')
    for ref in r['references']:
        if 'atlas' in ref and ref['atlas'] not in ALL_IDS: err(f, rid, 'references', 'reference')
        if 'url' in ref and (not ref['url'].startswith('https://') or not ref.get('title')): err(f, rid, 'references', 'reference')
    key = (frozenset(r['applies_to']), yaml.dump(r['when'], sort_keys=True), frozenset(r['techniques']))
    if key in seen: err(f, rid, '', f'duplicate_rule with {seen[key]}')
    seen[key] = rid
used = {t for r in rules.values() for t in r['techniques']}
nd = cov['not_decidable']
for t in T:
    if (t in used) == (t in nd): err('coverage', None, t, 'coverage')
for t, why in nd.items():
    if t not in T or len(why) < 20: err('coverage', None, t, 'coverage reason')
assert hdr['atlas_release'] == cov['atlas_release'] == '2026.10' and hdr['vocabulary'] == voc['version']

# ---- fingerprint (ADR 0008) ----
bundle = sorted(['rules/ruleset.yaml', 'rules/vocabulary.yaml', 'rules/coverage.yaml', 'data/atlas/id-changes.yaml'] + list(files))
h = hashlib.sha256(b'aegis-ruleset-bundle-v1\n')
h.update(b'atlas ' + hashlib.sha256(open('data/atlas/ATLAS-2026.10.yaml', 'rb').read()).hexdigest().encode() + b'\n')
for p in bundle:
    c = open(p, 'rb').read().replace(b'\r\n', b'\n')
    h.update(f'file {p} {len(c)}\n'.encode() + c + b'\n')
FP = h.hexdigest()

# ---- evaluation (A6, A7, ADR 0017) ----
SEV = {'info': 1, 'low': 2, 'medium': 3, 'high': 4, 'critical': 5}
MAT = {'Feasible': 1, 'Demonstrated': 2, 'Realized': 3}
DS = {'public': 1, 'internal': 2, 'confidential': 3, 'restricted': 4}
def band(x): return 'none' if x == 0 else 'critical' if x >= 40 else 'high' if x >= 20 else 'medium' if x >= 10 else 'low'
def assess(case, focus):
    assets = {a['id']: a for a in case['assets']}
    out = {}
    for l in case.get('links', []): out.setdefault(l['from'], []).append((l['rel'], l['to']))
    F = assets[focus]; ftype = F['type']
    eff = None
    if ftype == 'agent':
        srcs = [focus]
        for rel, to in out.get(focus, []):
            if rel == 'uses' and assets[to]['type'] in ('tool', 'mcp_server'):
                srcs.append(to)
                if assets[to]['type'] == 'mcp_server':
                    srcs += [t2 for r2, t2 in out.get(to, []) if r2 == 'provides']
        srcs = sorted(set(srcs), key=lambda s: (s != focus, s))
        whole = 'capabilities' not in F['attributes'] and len(srcs) == 1
        missing_src = ['capabilities' if s == focus else f"{assets[s]['type']}:{s}.capabilities" for s in srcs if 'capabilities' not in assets[s]['attributes']]
        present = set(x for s in srcs for x in assets[s]['attributes'].get('capabilities', []))
        eff = dict(whole=whole, present=present, missing=sorted(missing_src))
    def ev(c, asset, label, miss):
        attrs = asset['attributes']
        if 'all' in c or 'any' in c:
            k = 'all' if 'all' in c else 'any'; rs = [ev(x, asset, label, miss) for x in c[k]]
            if k == 'all': return 'F' if 'F' in rs else 'U' if 'U' in rs else 'T'
            return 'T' if 'T' in rs else 'U' if 'U' in rs else 'F'
        if 'not' in c:
            x = ev(c['not'], asset, label, miss); return {'T': 'F', 'F': 'T', 'U': 'U'}[x]
        if 'linked' in c:
            L = c['linked']; tg = sorted(t for r, t in out.get(asset['id'], []) if r == L['rel'] and assets[t]['type'] == L['type'])
            if not tg: return 'F'
            if 'where' not in L: return 'T'
            rs = [ev(L['where'], assets[t], f"{L['type']}:{t}.", miss) for t in tg]
            return 'T' if 'T' in rs else 'U' if 'U' in rs else 'F'
        a = c['attr']; op = [o for o in c if o != 'attr'][0]; v = c[op]
        if a == 'effective_capabilities':
            if op == 'known': return 'F' if eff['whole'] == v else 'T'
            if eff['whole']: miss.add('capabilities'); return 'U'
            vs = [v] if op == 'contains' else v
            st = ['P' if x in eff['present'] else ('U' if eff['missing'] else 'A') for x in vs]
            if op == 'contains_all': r = 'F' if 'A' in st else 'T' if all(s == 'P' for s in st) else 'U'
            else: r = 'T' if 'P' in st else 'F' if all(s == 'A' for s in st) else 'U'
            if r == 'U': miss.update(eff['missing'])
            return r
        if op == 'known': return 'T' if (a in attrs) == v else 'F'
        if a not in attrs: miss.add(label + a); return 'U'
        x = attrs[a]
        res = {'is': lambda: x == v, 'in': lambda: x in v, 'contains': lambda: v in x,
               'contains_any': lambda: any(y in x for y in v), 'contains_all': lambda: all(y in x for y in v)}[op]()
        return 'T' if res else 'F'
    findings = []
    for rid in sorted(rules):
        r = rules[rid]
        if ftype not in r['applies_to']: continue
        miss = set(); res = ev(r['when'], F, '', miss)
        if res == 'F': continue
        for t in r['techniques']:
            findings.append(dict(t=t, rule=rid, status='applies' if res == 'T' else 'undetermined', sev=r['severity'],
                                 missing=sorted(miss) if res == 'U' else []))
    ds = F['attributes'].get('data_sensitivity'); d = DS.get(ds, 4)
    techs = {}
    for fd in findings: techs.setdefault(fd['t'], []).append(fd)
    tres = []
    for t in sorted(techs):
        fs = techs[t]; st = 'applies' if any(f['status'] == 'applies' for f in fs) else 'undetermined'
        fs2 = [f for f in fs if f['status'] == st]; sev = max((f['sev'] for f in fs2), key=SEV.get)
        s = SEV[sev] * MAT[T[t]['maturity']] * d
        tres.append(dict(technique=t, status=st, severity=sev, rules=sorted(f['rule'] for f in fs2), score=s))
    # ADR 0022: each technique family (parent plus its sub-techniques) counts once, at its highest score
    fam = {}
    for x in tres:
        f = fam.setdefault(x['technique'].split('.')[0] + '.' + x['technique'].split('.')[1], {'applies': 0, 'undetermined': 0})
        f[x['status']] = max(f[x['status']], x['score'])
    total = sum(f['applies'] for f in fam.values())
    pot = sum(max(0, f['undetermined'] - f['applies']) for f in fam.values())
    rating = band(max([x['score'] for x in tres if x['status'] == 'applies'], default=0))
    prating = band(max([x['score'] for x in tres if x['status'] == 'undetermined'], default=0))
    qs = sorted({m for f in findings if f['status'] == 'undetermined' for m in f['missing']})
    if ds is None and 'data_sensitivity' not in qs: qs = ['data_sensitivity'] + qs
    return dict(asset=focus, type=ftype, data_sensitivity=ds or 'not answered (assumed restricted)', score=total, rating=rating,
                potential=pot, potential_rating=prating, techniques=tres, questions=qs,
                effective_capabilities=None if eff is None else ('missing' if eff['whole'] else
                    {c: ('present' if c in eff['present'] else 'unknown' if eff['missing'] else 'absent') for c in voc['value_sets']['capability']}))
results = {}
for case in sorted(glob.glob('rules/reference-agents/*/input.yaml')):
    case = case.replace('\\', '/'); c = ld(case); name = case.split('/')[-2]
    # validate attributes against vocabulary
    for a in c['assets']:
        for k, v in a['attributes'].items():
            if k not in A or a['type'] not in A[k]['applies_to'] or A[k].get('derived'): err(case, a['id'], k, 'attribute not allowed')
            elif A[k]['type'] == 'bool' and not isinstance(v, bool): err(case, a['id'], k, 'bad value')
            elif A[k]['type'] == 'enum' and v not in values(k): err(case, a['id'], k, 'bad value')
            elif A[k]['type'] == 'set' and (not isinstance(v, list) or any(x not in values(k) for x in v)): err(case, a['id'], k, 'bad value')
    for l in c['links']:
        if (next(a['type'] for a in c['assets'] if a['id'] == l['from']), l['rel'], next(a['type'] for a in c['assets'] if a['id'] == l['to'])) not in LINKS:
            err(case, None, str(l), 'bad link')
    results[name] = [assess(c, a['id']) for a in sorted(c['assets'], key=lambda a: a['id'])]
    exp = os.path.join(os.path.dirname(case), 'expected.yaml')
    with open(exp, 'w', encoding='utf-8', newline='\n') as fh:
        fh.write('# Expected profile per asset, computed by hand-written reference logic (not the engine) from rule set\n'
                 f'# aegis-core 1.0.0, fingerprint {FP}.\n# Review aid for the insta snapshots: snapshots must agree with this file.\n')
        yaml.safe_dump(results[name], fh, sort_keys=False, width=120)
print('\n'.join(errs) or 'NO ERRORS')
print('rules', len(rules), 'covered', len(used), 'not_decidable', len(nd), 'total', len(T), 'attributes', len(A))
print('fingerprint', FP)
for n, rs in results.items():
    for x in rs:
        print(n, x['asset'], 'score', x['score'], x['rating'], 'potential', x['potential'], x['potential_rating'],
              'applies', sum(t['status'] == 'applies' for t in x['techniques']), 'undet', sum(t['status'] != 'applies' for t in x['techniques']), 'q', len(x['questions']))
import pickle; pickle.dump(dict(rules=rules, files=files, results=results, FP=FP, used=used, tacs={t: tacs(t) for t in T}, mits=mits), open(sys.argv[2], 'wb'))
