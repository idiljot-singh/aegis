//! Turns the raw layer into the public model, collecting every problem instead of stopping at the first.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

use chrono::NaiveDate;

use crate::error::{AtlasError, Issue, clip};
use crate::ids::{
    AtlasId, CaseStudyId, EntityId, MitigationId, ParseIdError, SoftwareId, TacticId, TechniqueId,
    all_digits,
};
use crate::model::{
    AssociatedEntity, Atlas, AttackReference, Attribution, CaseStudy, Entity, Implementation,
    Mitigation, MitigationLink, PartialDate, ProcedureStep, Reference, RelationshipType, Software,
    Tactic, Technique, Usage, UsageTarget,
};
use crate::raw::{self, Common};

struct Ctx {
    issues: Vec<Issue>,
    uuids: BTreeMap<String, String>,
}

impl Ctx {
    fn add(&mut self, object: Option<&str>, path: impl Into<String>, message: impl Into<String>) {
        self.issues.push(Issue {
            object: object.map(str::to_owned),
            path: path.into(),
            message: message.into(),
        });
    }

    fn date(&mut self, object: Option<&str>, path: &str, s: &str) -> NaiveDate {
        parse_date(s).unwrap_or_else(|| {
            self.add(
                object,
                path,
                format!("not a valid YYYY-MM-DD date: {}", clip(s)),
            );
            NaiveDate::default()
        })
    }

    fn uuid(&mut self, object: &str, path: &str, uuid: &str) {
        if uuid.is_empty() {
            self.add(Some(object), path, "uuid is empty");
        } else if let Some(first) = self.uuids.get(uuid) {
            let msg = format!("uuid repeats the uuid of {first}");
            self.add(Some(object), path, msg);
        } else {
            self.uuids.insert(uuid.to_owned(), object.to_owned());
        }
    }
}

fn parse_date(s: &str) -> Option<NaiveDate> {
    let mut parts = s.split('-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || !all_digits(y, 4) || !all_digits(m, 2) || !all_digits(d, 2) {
        return None;
    }
    NaiveDate::from_ymd_opt(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
}

/// The fields every object shares, converted and checked.
struct Fields {
    uuid: String,
    name: String,
    description: String,
    references: Vec<Reference>,
    created: NaiveDate,
    modified: NaiveDate,
    attack_reference: Option<AttackReference>,
}

fn common<T: Common>(
    ctx: &mut Ctx,
    section: &str,
    key: &str,
    o: &T,
    expected_type: &str,
) -> Fields {
    let obj = Some(key);
    let p = |f: &str| format!("{section}.{key}.{f}");
    if o.object_type() != expected_type {
        let msg = format!(
            "expected {expected_type:?}, found {}",
            clip(o.object_type())
        );
        ctx.add(obj, p("object-type"), msg);
    }
    if o.name().is_empty() {
        ctx.add(obj, p("name"), "name is empty");
    }
    ctx.uuid(key, &p("uuid"), o.uuid());
    Fields {
        uuid: o.uuid().to_owned(),
        name: o.name().to_owned(),
        description: o.description().to_owned(),
        references: o
            .references()
            .iter()
            .map(|r| Reference {
                id: r.id.clone(),
                title: r.title.clone(),
                url: r.url.clone(),
            })
            .collect(),
        created: ctx.date(obj, &p("created-date"), o.created()),
        modified: ctx.date(obj, &p("modified-date"), o.modified()),
        attack_reference: o.attack_reference().map(|a| AttackReference {
            id: a.id.clone(),
            url: a.url.clone(),
        }),
    }
}

fn section<T: Common, I: Ord + Clone, O>(
    ctx: &mut Ctx,
    name: &str,
    expected_type: &str,
    raw: BTreeMap<String, T>,
    parse: fn(&str) -> Result<I, ParseIdError>,
    build: impl Fn(&mut Ctx, I, Fields, T) -> O,
) -> BTreeMap<I, O> {
    let mut out = BTreeMap::new();
    for (key, o) in raw {
        let Ok(id) = parse(&key) else {
            ctx.add(
                Some(&key),
                format!("{name}.{key}"),
                format!("map key {} is not a valid ID for this section", clip(&key)),
            );
            continue;
        };
        if o.id() != key {
            ctx.add(
                Some(&key),
                format!("{name}.{key}.id"),
                format!("id {} differs from the map key", clip(o.id())),
            );
            continue;
        }
        let f = common(ctx, name, &key, &o, expected_type);
        out.insert(id.clone(), build(ctx, id, f, o));
    }
    out
}

struct Head<'a> {
    id: &'a str,
    uuid: &'a str,
    object_type: &'a str,
    created: &'a str,
    modified: &'a str,
}

/// Checks `collection` or `matrix`; returns the modification date.
fn head(
    ctx: &mut Ctx,
    section: &str,
    expected_id: &str,
    expected_type: &str,
    h: Head<'_>,
) -> NaiveDate {
    let obj = Some(expected_id);
    if h.id != expected_id {
        ctx.add(
            obj,
            format!("{section}.id"),
            format!("expected {expected_id:?}, found {}", clip(h.id)),
        );
    }
    if h.object_type != expected_type {
        let msg = format!("expected {expected_type:?}, found {}", clip(h.object_type));
        ctx.add(obj, format!("{section}.object-type"), msg);
    }
    ctx.uuid(expected_id, &format!("{section}.uuid"), h.uuid);
    ctx.date(obj, &format!("{section}.created-date"), h.created);
    ctx.date(obj, &format!("{section}.modified-date"), h.modified)
}

/// Relationship data collected while checking entries, applied to the objects afterwards.
#[derive(Default)]
struct Rels {
    achieves: BTreeMap<TechniqueId, Vec<TacticId>>,
    specializes: BTreeMap<TechniqueId, Vec<TechniqueId>>,
    mitigates: Vec<MitigationLink>,
    employs: BTreeMap<CaseStudyId, Vec<(ProcedureStep, String)>>,
    cs_uses: BTreeMap<CaseStudyId, Vec<Usage>>,
    entity_uses: BTreeMap<EntityId, Vec<Usage>>,
    attributed: BTreeMap<CaseStudyId, Vec<Attribution>>,
    reported: BTreeMap<CaseStudyId, Vec<EntityId>>,
    implements: BTreeMap<SoftwareId, Vec<Implementation>>,
    sequences: Vec<(u32, TacticId)>,
    counts: BTreeMap<RelationshipType, usize>,
}

struct Walker<'a> {
    ctx: &'a mut Ctx,
    atlas: &'a Atlas,
    rels: Rels,
    seen: BTreeSet<(RelationshipType, String, String)>,
}

/// Required and optional extra fields per relationship type.
fn allowed_fields(rt: RelationshipType) -> (&'static [&'static str], &'static [&'static str]) {
    use RelationshipType as R;
    match rt {
        R::Achieves | R::Specializes | R::ReportedBy => (&[], &[]),
        R::Mitigates | R::Implements => (&["description"], &[]),
        R::Employs => (&["description", "tactic", "step-id", "leads-to"], &[]),
        R::Uses => (&["description"], &["activity-purpose"]),
        R::AttributedTo => (&["activity-purpose"], &["description"]),
        R::Sequences => (&["position"], &[]),
    }
}

fn usage_target(t: &AtlasId) -> Option<UsageTarget> {
    match t {
        AtlasId::Software(s) => Some(UsageTarget::Software(s.clone())),
        AtlasId::Technique(t) => Some(UsageTarget::Technique(t.clone())),
        _ => None,
    }
}

impl Walker<'_> {
    fn entry(
        &mut self,
        src: &str,
        src_id: Option<&AtlasId>,
        rt: RelationshipType,
        i: usize,
        e: &raw::Relationship,
    ) {
        let ty = rt.as_str();
        let path = format!("relationships.{src}.{ty}[{i}]");
        let obj = Some(src);
        *self.rels.counts.entry(rt).or_default() += 1;

        if e.source != src {
            let msg = format!("source {} differs from the outer key", clip(&e.source));
            self.ctx.add(obj, format!("{path}.source"), msg);
        }
        if e.relationship_type != ty {
            let msg = format!(
                "relationship-type {} differs from the inner key",
                clip(&e.relationship_type)
            );
            self.ctx.add(obj, format!("{path}.relationship-type"), msg);
        }

        let present = [
            ("description", e.description.is_some()),
            ("tactic", e.tactic.is_some()),
            ("step-id", e.step_id.is_some()),
            ("leads-to", e.leads_to.is_some()),
            ("activity-purpose", e.activity_purpose.is_some()),
            ("position", e.position.is_some()),
        ];
        let (required, optional) = allowed_fields(rt);
        for (field, has) in present {
            let req = required.contains(&field);
            if has && !req && !optional.contains(&field) {
                self.ctx.add(
                    obj,
                    format!("{path}.{field}"),
                    format!("field not allowed for {ty}"),
                );
            } else if !has && req {
                self.ctx.add(
                    obj,
                    format!("{path}.{field}"),
                    format!("missing required field for {ty}"),
                );
            }
        }

        let tail = if rt == RelationshipType::Employs {
            e.step_id.clone().unwrap_or_default()
        } else {
            e.target.clone()
        };
        if !self.seen.insert((rt, src.to_owned(), tail)) {
            self.ctx.add(obj, &path, "repeated relationship");
            return;
        }

        let tgt = match AtlasId::parse(&e.target) {
            Ok(t) if self.atlas.contains(&t) => t,
            _ => {
                let msg = format!("target {} does not exist", clip(&e.target));
                self.ctx.add(obj, format!("{path}.target"), msg);
                return;
            }
        };
        let desc = e.description.clone().unwrap_or_default();
        use AtlasId as A;
        use RelationshipType as R;
        let r = &mut self.rels;
        match (rt, src_id, &tgt) {
            (R::Achieves, Some(A::Technique(s)), A::Tactic(t)) => {
                r.achieves.entry(s.clone()).or_default().push(t.clone());
            }
            (R::Specializes, Some(A::Technique(s)), A::Technique(t)) => {
                r.specializes.entry(s.clone()).or_default().push(t.clone());
            }
            (R::Mitigates, Some(A::Mitigation(m)), A::Technique(t)) => {
                r.mitigates.push(MitigationLink {
                    mitigation: m.clone(),
                    technique: t.clone(),
                    description: desc,
                })
            }
            (R::Employs, Some(A::CaseStudy(c)), A::Technique(t)) => {
                let tactic = match e.tactic.as_deref().map(TacticId::from_str) {
                    Some(Ok(t)) if self.atlas.tactics.contains_key(&t) => t,
                    Some(_) => {
                        let msg = format!(
                            "tactic {} does not exist",
                            clip(e.tactic.as_deref().unwrap_or_default())
                        );
                        self.ctx.add(obj, format!("{path}.tactic"), msg);
                        return;
                    }
                    None => return,
                };
                let step = ProcedureStep {
                    step_id: e.step_id.clone().unwrap_or_default(),
                    technique: t.clone(),
                    tactic,
                    description: desc,
                    leads_to: e.leads_to.clone().unwrap_or_default(),
                };
                r.employs.entry(c.clone()).or_default().push((step, path));
            }
            (R::Uses, Some(s @ (A::CaseStudy(_) | A::Entity(_))), t)
                if usage_target(t).is_some() =>
            {
                let Some(target) = usage_target(t) else {
                    return;
                };
                let usage = Usage {
                    target,
                    description: desc,
                    activity_purpose: e.activity_purpose,
                };
                match s {
                    A::CaseStudy(c) => r.cs_uses.entry(c.clone()).or_default().push(usage),
                    A::Entity(x) => r.entity_uses.entry(x.clone()).or_default().push(usage),
                    _ => {}
                }
            }
            (R::AttributedTo, Some(A::CaseStudy(c)), A::Entity(en)) => {
                if let Some(activity_purpose) = e.activity_purpose {
                    r.attributed
                        .entry(c.clone())
                        .or_default()
                        .push(Attribution {
                            entity: en.clone(),
                            activity_purpose,
                            description: e.description.clone(),
                        });
                }
            }
            (R::ReportedBy, Some(A::CaseStudy(c)), A::Entity(en)) => {
                r.reported.entry(c.clone()).or_default().push(en.clone());
            }
            (R::Implements, Some(A::Software(s)), A::Technique(t)) => {
                r.implements
                    .entry(s.clone())
                    .or_default()
                    .push(Implementation {
                        technique: t.clone(),
                        description: desc,
                    });
            }
            (R::Sequences, None, A::Tactic(t)) => {
                if let Some(p) = e.position {
                    r.sequences.push((p, t.clone()));
                }
            }
            _ => self.ctx.add(
                obj,
                &path,
                "source or target kind is not allowed for this relationship type",
            ),
        }
    }
}

pub(crate) fn build(raw: raw::Root, sha256: [u8; 32]) -> Result<Atlas, AtlasError> {
    let mut ctx = Ctx {
        issues: Vec::new(),
        uuids: BTreeMap::new(),
    };

    // collection and matrix
    let c = &raw.collection;
    let modified = head(
        &mut ctx,
        "collection",
        "ATLAS-collection",
        "collection",
        Head {
            id: &c.id,
            uuid: &c.uuid,
            object_type: &c.object_type,
            created: &c.created_date,
            modified: &c.modified_date,
        },
    );
    if c.version.is_empty() {
        ctx.add(
            Some("ATLAS-collection"),
            "collection.version",
            "version is empty",
        );
    }
    let m = &raw.matrix;
    head(
        &mut ctx,
        "matrix",
        "ATLAS-matrix",
        "matrix",
        Head {
            id: &m.id,
            uuid: &m.uuid,
            object_type: &m.object_type,
            created: &m.created_date,
            modified: &m.modified_date,
        },
    );

    // objects
    let tactics = section(
        &mut ctx,
        "tactics",
        "tactic",
        raw.tactics,
        TacticId::from_str,
        |_, id, f, _| Tactic {
            id,
            uuid: f.uuid,
            name: f.name,
            description: f.description,
            references: f.references,
            created: f.created,
            modified: f.modified,
            attack_reference: f.attack_reference,
        },
    );
    let techniques = section(
        &mut ctx,
        "techniques",
        "technique",
        raw.techniques,
        TechniqueId::from_str,
        |ctx, id, f, o| {
            if o.platforms.is_empty() {
                ctx.add(
                    Some(id.as_str()),
                    format!("techniques.{id}.platforms"),
                    "technique has no platforms",
                );
            }
            Technique {
                id,
                uuid: f.uuid,
                name: f.name,
                description: f.description,
                references: f.references,
                created: f.created,
                modified: f.modified,
                attack_reference: f.attack_reference,
                platforms: o.platforms.into_iter().collect(),
                maturity: o.maturity,
                tactics: Vec::new(),
                parent: None,
                subtechniques: Vec::new(),
            }
        },
    );
    let mitigations = section(
        &mut ctx,
        "mitigations",
        "mitigation",
        raw.mitigations,
        MitigationId::from_str,
        |_, id, f, o| Mitigation {
            id,
            uuid: f.uuid,
            name: f.name,
            description: f.description,
            references: f.references,
            created: f.created,
            modified: f.modified,
            attack_reference: f.attack_reference,
            lifecycle_phases: o.lifecycle_phases.into_iter().collect(),
            categories: o.categories.into_iter().collect(),
        },
    );
    let case_studies = section(
        &mut ctx,
        "case-studies",
        "case-study",
        raw.case_studies,
        CaseStudyId::from_str,
        |ctx, id, f, o| {
            let obj = Some(id.as_str());
            let start = PartialDate {
                date: ctx.date(obj, &format!("case-studies.{id}.start-date"), &o.start_date),
                granularity: o.start_date_granularity,
            };
            let end = match (&o.end_date, o.end_date_granularity) {
                (Some(d), Some(granularity)) => Some(PartialDate {
                    date: ctx.date(obj, &format!("case-studies.{id}.end-date"), d),
                    granularity,
                }),
                (None, None) => None,
                _ => {
                    let msg =
                        "end-date and end-date-granularity must both be present or both absent";
                    ctx.add(obj, format!("case-studies.{id}.end-date"), msg);
                    None
                }
            };
            CaseStudy {
                id,
                uuid: f.uuid,
                name: f.name,
                description: f.description,
                references: f.references,
                created: f.created,
                modified: f.modified,
                attack_reference: f.attack_reference,
                kind: o.kind,
                target: o.target,
                actor: o.actor,
                reporter: o.reporter,
                start,
                end,
                procedure: Vec::new(),
                uses: Vec::new(),
                attributed_to: Vec::new(),
                reported_by: Vec::new(),
            }
        },
    );
    let entities = section(
        &mut ctx,
        "entities",
        "entity",
        raw.entities,
        EntityId::from_str,
        |_, id, f, o| Entity {
            id,
            uuid: f.uuid,
            name: f.name,
            description: f.description,
            references: f.references,
            created: f.created,
            modified: f.modified,
            attack_reference: f.attack_reference,
            entity_type: o.entity_type,
            associated_entities: o
                .associated_entities
                .into_iter()
                .map(|a| AssociatedEntity {
                    name: a.name,
                    description: a.description,
                })
                .collect(),
            uses: Vec::new(),
        },
    );
    let software = section(
        &mut ctx,
        "software",
        "software",
        raw.software,
        SoftwareId::from_str,
        |_, id, f, o| Software {
            id,
            uuid: f.uuid,
            name: f.name,
            description: f.description,
            references: f.references,
            created: f.created,
            modified: f.modified,
            attack_reference: f.attack_reference,
            software_type: o.software_type,
            categories: o.software_categories.into_iter().collect(),
            aliases: o.aliases,
            implements: Vec::new(),
        },
    );

    let mut atlas = Atlas {
        format_version: raw.format_version,
        release: raw.collection.version.clone(),
        modified,
        sha256,
        tactics,
        techniques,
        mitigations,
        case_studies,
        entities,
        software,
        tactic_order: Vec::new(),
        mitigation_links: Vec::new(),
        links_by_technique: BTreeMap::new(),
        links_by_mitigation: BTreeMap::new(),
        employing: BTreeMap::new(),
        relationship_counts: BTreeMap::new(),
    };

    // relationships: check each entry, collect
    let mut walker = Walker {
        ctx: &mut ctx,
        atlas: &atlas,
        rels: Rels::default(),
        seen: BTreeSet::new(),
    };
    for (src, by_type) in &raw.relationships {
        let src_id = AtlasId::parse(src)
            .ok()
            .filter(|i| walker.atlas.contains(i));
        if src_id.is_none() && src != "ATLAS-matrix" {
            walker.ctx.add(
                Some(src),
                format!("relationships.{src}"),
                "source does not exist",
            );
            continue;
        }
        for (ty, entries) in by_type {
            let Some(rt) = RelationshipType::parse(ty) else {
                let msg = format!("unknown relationship type {}", clip(ty));
                walker
                    .ctx
                    .add(Some(src), format!("relationships.{src}.{ty}"), msg);
                continue;
            };
            for (i, e) in entries.iter().enumerate() {
                walker.entry(src, src_id.as_ref(), rt, i, e);
            }
        }
    }
    let mut rels = walker.rels;

    // tactic order from the matrix `sequences`
    let mut seq = std::mem::take(&mut rels.sequences);
    seq.sort();
    let seq_path = "relationships.ATLAS-matrix.sequences";
    if !seq.iter().zip(1u32..).all(|((p, _), n)| *p == n) {
        ctx.add(
            Some("ATLAS-matrix"),
            seq_path,
            "positions must be exactly 1..=N with no gaps or repeats",
        );
    }
    let seq_tactics: BTreeSet<&TacticId> = seq.iter().map(|(_, t)| t).collect();
    if seq.len() != atlas.tactics.len() || !atlas.tactics.keys().all(|k| seq_tactics.contains(k)) {
        ctx.add(
            Some("ATLAS-matrix"),
            seq_path,
            "every tactic must appear exactly once",
        );
    }
    atlas.tactic_order = seq.into_iter().map(|(_, t)| t).collect();
    let order: BTreeMap<TacticId, usize> = atlas
        .tactic_order
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, t)| (t, i))
        .collect();

    // techniques: tactics, parent, sub-techniques
    let all_techniques: BTreeSet<TechniqueId> = atlas.techniques.keys().cloned().collect();
    let mut children: BTreeMap<TechniqueId, Vec<TechniqueId>> = BTreeMap::new();
    for (id, t) in &mut atlas.techniques {
        let obj = Some(id.as_str());
        let mut tactics = rels.achieves.remove(id).unwrap_or_default();
        if tactics.is_empty() {
            ctx.add(
                obj,
                format!("relationships.{id}.achieves"),
                "technique has no achieves relationship",
            );
        }
        tactics.sort_by_key(|t| order.get(t).copied());
        t.tactics = tactics;
        let specializes = rels.specializes.remove(id).unwrap_or_default();
        match id.parent() {
            Some(parent) => {
                if specializes.as_slice() != std::slice::from_ref(&parent) {
                    let msg = format!(
                        "sub-technique must have exactly one specializes, targeting its parent {parent}"
                    );
                    ctx.add(obj, format!("relationships.{id}.specializes"), msg);
                }
                if all_techniques.contains(&parent) {
                    children.entry(parent.clone()).or_default().push(id.clone());
                } else {
                    ctx.add(
                        obj,
                        format!("techniques.{id}"),
                        format!("parent technique {parent} does not exist"),
                    );
                }
                t.parent = Some(parent);
            }
            None if !specializes.is_empty() => {
                ctx.add(
                    obj,
                    format!("relationships.{id}.specializes"),
                    "a top-level technique cannot specialize another",
                );
            }
            None => {}
        }
    }
    for (parent, kids) in children {
        if let Some(t) = atlas.techniques.get_mut(&parent) {
            t.subtechniques = kids;
        }
    }

    // case studies
    let mut employing: BTreeMap<TechniqueId, BTreeSet<CaseStudyId>> = BTreeMap::new();
    for (id, cs) in &mut atlas.case_studies {
        let obj = Some(id.as_str());
        let steps = rels.employs.remove(id).unwrap_or_default();
        let step_ids: BTreeSet<&str> = steps.iter().map(|(s, _)| s.step_id.as_str()).collect();
        for (s, path) in &steps {
            if !atlas
                .techniques
                .get(&s.technique)
                .is_some_and(|t| t.tactics.contains(&s.tactic))
            {
                let msg = format!(
                    "tactic {} is not one of the tactics of {}",
                    s.tactic, s.technique
                );
                ctx.add(obj, format!("{path}.tactic"), msg);
            }
            for (j, next) in s.leads_to.iter().enumerate() {
                if !step_ids.contains(next.as_str()) {
                    let msg = format!("leads-to names no step of this case study: {}", clip(next));
                    ctx.add(obj, format!("{path}.leads-to[{j}]"), msg);
                }
            }
            employing
                .entry(s.technique.clone())
                .or_default()
                .insert(id.clone());
        }
        cs.procedure = steps.into_iter().map(|(s, _)| s).collect();
        cs.uses = rels.cs_uses.remove(id).unwrap_or_default();
        cs.attributed_to = rels.attributed.remove(id).unwrap_or_default();
        cs.reported_by = rels.reported.remove(id).unwrap_or_default();
    }
    atlas.employing = employing
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect();

    for (id, e) in &mut atlas.entities {
        e.uses = rels.entity_uses.remove(id).unwrap_or_default();
    }
    for (id, s) in &mut atlas.software {
        s.implements = rels.implements.remove(id).unwrap_or_default();
    }

    // mitigation links and indexes
    let mut links = std::mem::take(&mut rels.mitigates);
    links.sort_by(|a, b| (&a.mitigation, &a.technique).cmp(&(&b.mitigation, &b.technique)));
    for l in &links {
        atlas
            .links_by_technique
            .entry(l.technique.clone())
            .or_default()
            .push(l.clone());
        atlas
            .links_by_mitigation
            .entry(l.mitigation.clone())
            .or_default()
            .push(l.clone());
    }
    atlas.mitigation_links = links;
    atlas.relationship_counts = rels.counts;

    if ctx.issues.is_empty() {
        Ok(atlas)
    } else {
        Err(AtlasError::Invalid { issues: ctx.issues })
    }
}
