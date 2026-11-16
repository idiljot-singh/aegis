//! The validated, read-only ATLAS model.
//!
//! Every `description` field is untrusted text kept verbatim: ATLAS quotes real attack payloads.
//! Render it with HTML disabled and images not loaded (ADR 0011).

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use serde::Deserialize;

use crate::ids::{AtlasId, CaseStudyId, EntityId, MitigationId, SoftwareId, TacticId, TechniqueId};

macro_rules! string_enum {
    ($(#[$m:meta])* $name:ident { $($(#[$vm:meta])* $var:ident = $s:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
        pub enum $name {
            $($(#[$vm])* #[serde(rename = $s)] $var),+
        }
    };
}

string_enum!(
    /// Where a technique applies.
    Platform {
        /// Enterprise systems.
        Enterprise = "Enterprise",
        /// Predictive AI systems.
        PredictiveAi = "Predictive AI",
        /// Generative AI systems.
        GenerativeAi = "Generative AI",
        /// Agentic AI systems.
        AgenticAi = "Agentic AI",
    }
);
string_enum!(
    /// How far a technique has been shown to work.
    Maturity {
        /// Shown to be possible.
        Feasible = "Feasible",
        /// Shown in a demonstration.
        Demonstrated = "Demonstrated",
        /// Seen in a real attack.
        Realized = "Realized",
    }
);
string_enum!(
    /// A phase of the AI system lifecycle.
    LifecyclePhase {
        /// Business and Data Understanding.
        BusinessAndDataUnderstanding = "Business and Data Understanding",
        /// Data Preparation.
        DataPreparation = "Data Preparation",
        /// AI Model Engineering.
        AiModelEngineering = "AI Model Engineering",
        /// AI Model Evaluation.
        AiModelEvaluation = "AI Model Evaluation",
        /// Deployment.
        Deployment = "Deployment",
        /// Monitoring and Maintenance.
        MonitoringAndMaintenance = "Monitoring and Maintenance",
    }
);
string_enum!(
    /// The kind of a mitigation.
    MitigationCategory {
        /// Policy.
        Policy = "Policy",
        /// Technical, AI specific.
        TechnicalAi = "Technical - AI",
        /// Technical, cyber.
        TechnicalCyber = "Technical - Cyber",
    }
);
string_enum!(
    /// Whether a case study is an exercise or a real incident.
    CaseStudyType {
        /// A red team exercise.
        Exercise = "Exercise",
        /// A real incident.
        Incident = "Incident",
    }
);
string_enum!(
    /// How precise a date is.
    DateGranularity {
        /// Only the year is meaningful.
        Year = "Year",
        /// Year and month are meaningful.
        Month = "Month",
        /// The full date is meaningful.
        Day = "Day",
    }
);
string_enum!(
    /// The kind of an entity.
    EntityType {
        /// An organization.
        Organization = "Organization",
        /// A team.
        Team = "Team",
        /// A person.
        Individual = "Individual",
        /// A tracked cluster of activity.
        ActivityCluster = "Activity Cluster",
    }
);
string_enum!(
    /// Whether software is a tool or malware.
    SoftwareType {
        /// A tool.
        Tool = "Tool",
        /// Malware.
        Malware = "Malware",
    }
);
string_enum!(
    /// What form software takes.
    SoftwareCategory {
        /// A program.
        Program = "program",
        /// A library.
        Library = "library",
        /// A service.
        Service = "service",
        /// An AI agent.
        AiAgent = "ai-agent",
        /// An AI agent framework.
        AiAgentFramework = "ai-agent-framework",
        /// An AI agent integration.
        AiAgentIntegration = "ai-agent-integration",
        /// A prompt package.
        PromptPackage = "prompt-package",
    }
);
string_enum!(
    /// Why an activity was carried out.
    ActivityPurpose {
        /// A security evaluation.
        SecurityEvaluation = "Security Evaluation",
        /// An adversarial operation.
        AdversarialOperation = "Adversarial Operation",
        /// An unintended consequence.
        UnintendedConsequence = "Unintended Consequence",
    }
);

/// The nine relationship types in `relationships`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RelationshipType {
    /// Technique achieves tactic.
    Achieves,
    /// Sub-technique specializes technique.
    Specializes,
    /// Mitigation mitigates technique.
    Mitigates,
    /// Case study employs technique.
    Employs,
    /// Case study or entity uses software or a technique.
    Uses,
    /// Case study is attributed to an entity.
    AttributedTo,
    /// Case study was reported by an entity.
    ReportedBy,
    /// Software implements technique.
    Implements,
    /// Matrix sequences tactics.
    Sequences,
}

impl RelationshipType {
    /// The spelling used in the ATLAS file.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Achieves => "achieves",
            Self::Specializes => "specializes",
            Self::Mitigates => "mitigates",
            Self::Employs => "employs",
            Self::Uses => "uses",
            Self::AttributedTo => "attributed-to",
            Self::ReportedBy => "reported-by",
            Self::Implements => "implements",
            Self::Sequences => "sequences",
        }
    }

    pub(crate) fn parse(s: &str) -> Option<Self> {
        [
            Self::Achieves,
            Self::Specializes,
            Self::Mitigates,
            Self::Employs,
            Self::Uses,
            Self::AttributedTo,
            Self::ReportedBy,
            Self::Implements,
            Self::Sequences,
        ]
        .into_iter()
        .find(|t| t.as_str() == s)
    }
}

/// A source reference. `url` may be `http://`; it is data, never fetched here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// Reference ID (may repeat inside one object).
    pub id: String,
    /// Title.
    pub title: String,
    /// URL.
    pub url: String,
}

/// The matching MITRE ATT&CK object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttackReference {
    /// ATT&CK ID.
    pub id: String,
    /// ATT&CK URL.
    pub url: String,
}

/// A date that may only be known to the year or month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartialDate {
    /// The date as written (day and month are `01` when not known).
    pub date: NaiveDate,
    /// How much of `date` is meaningful.
    pub granularity: DateGranularity,
}

/// A tactic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tactic {
    /// ID.
    pub id: TacticId,
    /// UUID.
    pub uuid: String,
    /// Name.
    pub name: String,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// References.
    pub references: Vec<Reference>,
    /// Creation date.
    pub created: NaiveDate,
    /// Last modification date.
    pub modified: NaiveDate,
    /// ATT&CK counterpart, if any.
    pub attack_reference: Option<AttackReference>,
}

/// A technique or sub-technique.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Technique {
    /// ID.
    pub id: TechniqueId,
    /// UUID.
    pub uuid: String,
    /// Name.
    pub name: String,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// References.
    pub references: Vec<Reference>,
    /// Creation date.
    pub created: NaiveDate,
    /// Last modification date.
    pub modified: NaiveDate,
    /// ATT&CK counterpart, if any.
    pub attack_reference: Option<AttackReference>,
    /// Platforms (never empty).
    pub platforms: BTreeSet<Platform>,
    /// Maturity.
    pub maturity: Maturity,
    /// Tactics it achieves, in matrix order.
    pub tactics: Vec<TacticId>,
    /// Parent technique, for a sub-technique.
    pub parent: Option<TechniqueId>,
    /// Sub-techniques, ascending.
    pub subtechniques: Vec<TechniqueId>,
}

/// A mitigation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mitigation {
    /// ID.
    pub id: MitigationId,
    /// UUID.
    pub uuid: String,
    /// Name.
    pub name: String,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// References.
    pub references: Vec<Reference>,
    /// Creation date.
    pub created: NaiveDate,
    /// Last modification date.
    pub modified: NaiveDate,
    /// ATT&CK counterpart, if any.
    pub attack_reference: Option<AttackReference>,
    /// Lifecycle phases it applies to.
    pub lifecycle_phases: BTreeSet<LifecyclePhase>,
    /// Categories.
    pub categories: BTreeSet<MitigationCategory>,
}

/// One step of a case study procedure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcedureStep {
    /// Step ID, unique inside the case study.
    pub step_id: String,
    /// The technique used.
    pub technique: TechniqueId,
    /// The tactic the step served (one of the technique's tactics).
    pub tactic: TacticId,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// IDs of the steps that follow.
    pub leads_to: Vec<String>,
}

/// What a `uses` relationship points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageTarget {
    /// A software item.
    Software(SoftwareId),
    /// A technique.
    Technique(TechniqueId),
}

/// A `uses` relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Usage {
    /// What is used.
    pub target: UsageTarget,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// Why, if stated.
    pub activity_purpose: Option<ActivityPurpose>,
}

/// An `attributed-to` relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribution {
    /// The entity.
    pub entity: EntityId,
    /// Why.
    pub activity_purpose: ActivityPurpose,
    /// Untrusted Markdown text, verbatim, if present.
    pub description: Option<String>,
}

/// A case study.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseStudy {
    /// ID.
    pub id: CaseStudyId,
    /// UUID.
    pub uuid: String,
    /// Name.
    pub name: String,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// References.
    pub references: Vec<Reference>,
    /// Creation date.
    pub created: NaiveDate,
    /// Last modification date.
    pub modified: NaiveDate,
    /// ATT&CK counterpart, if any.
    pub attack_reference: Option<AttackReference>,
    /// Exercise or incident.
    pub kind: CaseStudyType,
    /// The target, as free text.
    pub target: String,
    /// The actor, as free text.
    pub actor: Option<String>,
    /// The reporter, as free text.
    pub reporter: Option<String>,
    /// Start date.
    pub start: PartialDate,
    /// End date, if known.
    pub end: Option<PartialDate>,
    /// Procedure steps, in file order.
    pub procedure: Vec<ProcedureStep>,
    /// Software and techniques used.
    pub uses: Vec<Usage>,
    /// Attributions.
    pub attributed_to: Vec<Attribution>,
    /// Reporting entities.
    pub reported_by: Vec<EntityId>,
}

/// An entity named in the `associated-entities` list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssociatedEntity {
    /// Name.
    pub name: String,
    /// Untrusted Markdown text, verbatim, if present.
    pub description: Option<String>,
}

/// An entity (organization, team, person or activity cluster).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entity {
    /// ID.
    pub id: EntityId,
    /// UUID.
    pub uuid: String,
    /// Name.
    pub name: String,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// References.
    pub references: Vec<Reference>,
    /// Creation date.
    pub created: NaiveDate,
    /// Last modification date.
    pub modified: NaiveDate,
    /// ATT&CK counterpart, if any.
    pub attack_reference: Option<AttackReference>,
    /// Kind of entity.
    pub entity_type: EntityType,
    /// Associated entities.
    pub associated_entities: Vec<AssociatedEntity>,
    /// Software and techniques used.
    pub uses: Vec<Usage>,
}

/// An `implements` relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Implementation {
    /// The technique implemented.
    pub technique: TechniqueId,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
}

/// A tool or malware item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Software {
    /// ID.
    pub id: SoftwareId,
    /// UUID.
    pub uuid: String,
    /// Name.
    pub name: String,
    /// Untrusted Markdown text, verbatim.
    pub description: String,
    /// References.
    pub references: Vec<Reference>,
    /// Creation date.
    pub created: NaiveDate,
    /// Last modification date.
    pub modified: NaiveDate,
    /// ATT&CK counterpart, if any.
    pub attack_reference: Option<AttackReference>,
    /// Tool or malware.
    pub software_type: SoftwareType,
    /// Categories.
    pub categories: BTreeSet<SoftwareCategory>,
    /// Other names.
    pub aliases: Vec<String>,
    /// Techniques it implements.
    pub implements: Vec<Implementation>,
}

/// A `mitigates` relationship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MitigationLink {
    /// The mitigation.
    pub mitigation: MitigationId,
    /// The technique it mitigates.
    pub technique: TechniqueId,
    /// Untrusted Markdown text, verbatim: how the mitigation applies to the technique.
    pub description: String,
}

/// Object and relationship counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counts {
    /// Tactics.
    pub tactics: usize,
    /// Techniques, including sub-techniques.
    pub techniques: usize,
    /// Sub-techniques only.
    pub subtechniques: usize,
    /// Mitigations.
    pub mitigations: usize,
    /// Case studies.
    pub case_studies: usize,
    /// Entities.
    pub entities: usize,
    /// Software items.
    pub software: usize,
    /// Relationship entries per type.
    pub relationships: BTreeMap<RelationshipType, usize>,
}

/// A validated ATLAS release. Never mutated after loading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Atlas {
    pub(crate) format_version: String,
    pub(crate) release: String,
    pub(crate) modified: NaiveDate,
    pub(crate) sha256: [u8; 32],
    pub(crate) tactics: BTreeMap<TacticId, Tactic>,
    pub(crate) techniques: BTreeMap<TechniqueId, Technique>,
    pub(crate) mitigations: BTreeMap<MitigationId, Mitigation>,
    pub(crate) case_studies: BTreeMap<CaseStudyId, CaseStudy>,
    pub(crate) entities: BTreeMap<EntityId, Entity>,
    pub(crate) software: BTreeMap<SoftwareId, Software>,
    pub(crate) tactic_order: Vec<TacticId>,
    pub(crate) mitigation_links: Vec<MitigationLink>,
    pub(crate) links_by_technique: BTreeMap<TechniqueId, Vec<MitigationLink>>,
    pub(crate) links_by_mitigation: BTreeMap<MitigationId, Vec<MitigationLink>>,
    pub(crate) employing: BTreeMap<TechniqueId, Vec<CaseStudyId>>,
    pub(crate) relationship_counts: BTreeMap<RelationshipType, usize>,
}

impl Atlas {
    /// The release name, for example `2026.10`.
    pub fn release(&self) -> &str {
        &self.release
    }

    /// The data format version, for example `6.1.0`.
    pub fn format_version(&self) -> &str {
        &self.format_version
    }

    /// The collection's modification date.
    pub fn modified(&self) -> NaiveDate {
        self.modified
    }

    /// SHA-256 of the parsed bytes, lowercase hex.
    pub fn sha256_hex(&self) -> String {
        crate::hex(&self.sha256)
    }

    /// Look up a tactic.
    pub fn tactic(&self, id: &TacticId) -> Option<&Tactic> {
        self.tactics.get(id)
    }

    /// Look up a technique or sub-technique.
    pub fn technique(&self, id: &TechniqueId) -> Option<&Technique> {
        self.techniques.get(id)
    }

    /// Look up a mitigation.
    pub fn mitigation(&self, id: &MitigationId) -> Option<&Mitigation> {
        self.mitigations.get(id)
    }

    /// Look up a case study.
    pub fn case_study(&self, id: &CaseStudyId) -> Option<&CaseStudy> {
        self.case_studies.get(id)
    }

    /// Look up an entity.
    pub fn entity(&self, id: &EntityId) -> Option<&Entity> {
        self.entities.get(id)
    }

    /// Look up a software item.
    pub fn software(&self, id: &SoftwareId) -> Option<&Software> {
        self.software.get(id)
    }

    /// True if an object with this ID exists in this release.
    pub fn contains(&self, id: &AtlasId) -> bool {
        match id {
            AtlasId::Tactic(i) => self.tactics.contains_key(i),
            AtlasId::Technique(i) => self.techniques.contains_key(i),
            AtlasId::Mitigation(i) => self.mitigations.contains_key(i),
            AtlasId::CaseStudy(i) => self.case_studies.contains_key(i),
            AtlasId::Entity(i) => self.entities.contains_key(i),
            AtlasId::Software(i) => self.software.contains_key(i),
        }
    }

    /// Tactics in matrix order.
    pub fn tactics(&self) -> impl Iterator<Item = &Tactic> {
        self.tactic_order
            .iter()
            .filter_map(|id| self.tactics.get(id))
    }

    /// Tactic IDs in matrix order.
    pub fn tactic_order(&self) -> &[TacticId] {
        &self.tactic_order
    }

    /// Techniques in ascending ID order, each followed by its sub-techniques.
    pub fn techniques(&self) -> impl Iterator<Item = &Technique> {
        self.techniques.values()
    }

    /// Mitigations in ascending ID order.
    pub fn mitigations(&self) -> impl Iterator<Item = &Mitigation> {
        self.mitigations.values()
    }

    /// Case studies in ascending ID order.
    pub fn case_studies(&self) -> impl Iterator<Item = &CaseStudy> {
        self.case_studies.values()
    }

    /// Entities in ascending ID order.
    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }

    /// Software items in ascending ID order.
    pub fn software_items(&self) -> impl Iterator<Item = &Software> {
        self.software.values()
    }

    /// Every mitigation link, sorted by mitigation then technique.
    pub fn mitigation_links(&self) -> &[MitigationLink] {
        &self.mitigation_links
    }

    /// Mitigations of a technique, sorted by mitigation ID; empty if none.
    pub fn mitigations_for(&self, technique: &TechniqueId) -> &[MitigationLink] {
        self.links_by_technique
            .get(technique)
            .map_or(&[], Vec::as_slice)
    }

    /// Techniques a mitigation applies to, sorted by technique ID; empty if none.
    pub fn techniques_mitigated_by(&self, mitigation: &MitigationId) -> &[MitigationLink] {
        self.links_by_mitigation
            .get(mitigation)
            .map_or(&[], Vec::as_slice)
    }

    /// Case studies that employ a technique, ascending, no duplicates.
    pub fn case_studies_employing(&self, technique: &TechniqueId) -> &[CaseStudyId] {
        self.employing.get(technique).map_or(&[], Vec::as_slice)
    }

    /// Object and relationship counts.
    pub fn counts(&self) -> Counts {
        Counts {
            tactics: self.tactics.len(),
            techniques: self.techniques.len(),
            subtechniques: self
                .techniques
                .keys()
                .filter(|i| i.is_subtechnique())
                .count(),
            mitigations: self.mitigations.len(),
            case_studies: self.case_studies.len(),
            entities: self.entities.len(),
            software: self.software.len(),
            relationships: self.relationship_counts.clone(),
        }
    }
}
