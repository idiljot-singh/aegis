//! Private serde structs that mirror the 6.1.0 file exactly. Unknown fields are errors.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::model::{
    ActivityPurpose, CaseStudyType, DateGranularity, EntityType, LifecyclePhase, Maturity,
    MitigationCategory, Platform, SoftwareCategory, SoftwareType,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Root {
    pub format_version: String,
    pub collection: Collection,
    pub matrix: Matrix,
    pub tactics: BTreeMap<String, Tactic>,
    pub techniques: BTreeMap<String, Technique>,
    pub mitigations: BTreeMap<String, Mitigation>,
    pub case_studies: BTreeMap<String, CaseStudy>,
    pub entities: BTreeMap<String, Entity>,
    pub software: BTreeMap<String, Software>,
    pub relationships: BTreeMap<String, BTreeMap<String, Vec<Relationship>>>,
}

// Fields that are only present so `deny_unknown_fields` accepts the file are never read.
#[allow(dead_code)]
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Collection {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub version: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
}

#[allow(dead_code)]
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Matrix {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Reference {
    pub id: String,
    pub title: String,
    pub url: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AttackReference {
    pub id: String,
    pub url: String,
}

/// The fields every object kind shares.
pub(crate) trait Common {
    fn id(&self) -> &str;
    fn object_type(&self) -> &str;
    fn name(&self) -> &str;
    fn uuid(&self) -> &str;
    fn description(&self) -> &str;
    fn created(&self) -> &str;
    fn modified(&self) -> &str;
    fn references(&self) -> &[Reference];
    fn attack_reference(&self) -> Option<&AttackReference>;
}

macro_rules! common {
    ($t:ty) => {
        impl Common for $t {
            fn id(&self) -> &str {
                &self.id
            }
            fn object_type(&self) -> &str {
                &self.object_type
            }
            fn name(&self) -> &str {
                &self.name
            }
            fn uuid(&self) -> &str {
                &self.uuid
            }
            fn description(&self) -> &str {
                &self.description
            }
            fn created(&self) -> &str {
                &self.created_date
            }
            fn modified(&self) -> &str {
                &self.modified_date
            }
            fn references(&self) -> &[Reference] {
                &self.references
            }
            fn attack_reference(&self) -> Option<&AttackReference> {
                self.attack_reference.as_ref()
            }
        }
    };
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Tactic {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
    pub attack_reference: Option<AttackReference>,
}
common!(Tactic);

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Technique {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
    pub attack_reference: Option<AttackReference>,
    pub platforms: Vec<Platform>,
    pub maturity: Maturity,
}
common!(Technique);

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Mitigation {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
    pub attack_reference: Option<AttackReference>,
    pub lifecycle_phases: Vec<LifecyclePhase>,
    pub categories: Vec<MitigationCategory>,
}
common!(Mitigation);

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct CaseStudy {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
    pub attack_reference: Option<AttackReference>,
    #[serde(rename = "type")]
    pub kind: CaseStudyType,
    pub target: String,
    pub actor: Option<String>,
    pub reporter: Option<String>,
    pub start_date: String,
    pub start_date_granularity: DateGranularity,
    pub end_date: Option<String>,
    pub end_date_granularity: Option<DateGranularity>,
}
common!(CaseStudy);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssociatedEntity {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Entity {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
    pub attack_reference: Option<AttackReference>,
    pub entity_type: EntityType,
    pub associated_entities: Vec<AssociatedEntity>,
}
common!(Entity);

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Software {
    pub name: String,
    pub description: String,
    pub references: Vec<Reference>,
    pub created_date: String,
    pub modified_date: String,
    pub id: String,
    pub uuid: String,
    pub object_type: String,
    pub attack_reference: Option<AttackReference>,
    pub software_type: SoftwareType,
    pub software_categories: Vec<SoftwareCategory>,
    pub aliases: Vec<String>,
}
common!(Software);

/// One relationship entry. Which optional fields are allowed depends on the type (checked in validation).
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Relationship {
    pub source: String,
    pub target: String,
    pub relationship_type: String,
    pub description: Option<String>,
    pub tactic: Option<String>,
    pub step_id: Option<String>,
    pub leads_to: Option<Vec<String>>,
    pub activity_purpose: Option<ActivityPurpose>,
    pub position: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IdChanges {
    pub format: u32,
    pub changes: Vec<IdChange>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IdChange {
    pub from: String,
    pub to: Vec<String>,
    pub release: String,
    pub source: String,
    #[serde(default)]
    pub note: String,
}
