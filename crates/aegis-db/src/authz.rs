//! Roles, permissions and token scopes (ADR 0005). The table lives here and nowhere else.

use std::collections::BTreeSet;

macro_rules! str_enum {
    ($(#[$m:meta])* $name:ident { $($var:ident = $s:literal),+ $(,)? }) => {
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
        pub enum $name { $(#[serde(rename = $s)] $var),+ }
        impl $name {
            /// Every value, in declaration order.
            pub const ALL: &'static [$name] = &[$($name::$var),+];
            /// The wire and database spelling.
            pub fn as_str(self) -> &'static str { match self { $($name::$var => $s),+ } }
            /// Parse the wire spelling.
            pub fn parse(s: &str) -> Option<Self> { match s { $($s => Some($name::$var),)+ _ => None } }
        }
    };
}

str_enum!(
    /// A role in one tenant.
    Role {
        Admin = "admin",
        SecurityAnalyst = "security_analyst",
        Developer = "developer",
        Auditor = "auditor",
    }
);

str_enum!(
    /// A permission a route or tool requires.
    Permission {
        AtlasRead = "atlas:read",
        AssetsRead = "assets:read",
        AssetsWrite = "assets:write",
        AssessmentsRead = "assessments:read",
        AssessmentsRun = "assessments:run",
        ControlsRead = "controls:read",
        ControlsImplement = "controls:implement",
        ControlsWrite = "controls:write",
        RiskRequest = "risk:request",
        RiskApprove = "risk:approve",
        IntelRead = "intel:read",
        IntelReview = "intel:review",
        ScansImport = "scans:import",
        ReportsExport = "reports:export",
        AuditRead = "audit:read",
        TokensOwn = "tokens:own",
        TokensManageAll = "tokens:manage_all",
        MembersManage = "members:manage",
        TenantConfigure = "tenant:configure",
        AssistantUse = "assistant:use",
    }
);

str_enum!(
    /// A scope an API token may hold.
    Scope {
        AtlasRead = "atlas:read",
        AssetsRead = "assets:read",
        AssetsWrite = "assets:write",
        AssessmentsRead = "assessments:read",
        AssessmentsRun = "assessments:run",
        ControlsRead = "controls:read",
        ControlsImplement = "controls:implement",
        ControlsWrite = "controls:write",
        IntelRead = "intel:read",
        ScansImport = "scans:import",
        ReportsExport = "reports:export",
        AuditRead = "audit:read",
    }
);

/// ADR 0005 table, one `match`.
pub fn role_allows(role: Role, p: Permission) -> bool {
    use Permission as P;
    use Role::*;
    match p {
        P::AtlasRead
        | P::AssetsRead
        | P::AssessmentsRead
        | P::ControlsRead
        | P::IntelRead
        | P::TokensOwn
        | P::AssistantUse => true,
        P::AssetsWrite
        | P::AssessmentsRun
        | P::ScansImport
        | P::ControlsImplement
        | P::RiskRequest => {
            matches!(role, Admin | SecurityAnalyst | Developer)
        }
        P::ControlsWrite | P::RiskApprove | P::IntelReview => {
            matches!(role, Admin | SecurityAnalyst)
        }
        P::ReportsExport => matches!(role, Admin | SecurityAnalyst | Auditor),
        P::AuditRead => matches!(role, Admin | Auditor),
        P::TokensManageAll | P::MembersManage | P::TenantConfigure => role == Admin,
    }
}

/// The permission a scope stands for.
pub fn scope_permission(s: Scope) -> Permission {
    match s {
        Scope::AtlasRead => Permission::AtlasRead,
        Scope::AssetsRead => Permission::AssetsRead,
        Scope::AssetsWrite => Permission::AssetsWrite,
        Scope::AssessmentsRead => Permission::AssessmentsRead,
        Scope::AssessmentsRun => Permission::AssessmentsRun,
        Scope::ControlsRead => Permission::ControlsRead,
        Scope::ControlsImplement => Permission::ControlsImplement,
        Scope::ControlsWrite => Permission::ControlsWrite,
        Scope::IntelRead => Permission::IntelRead,
        Scope::ScansImport => Permission::ScansImport,
        Scope::ReportsExport => Permission::ReportsExport,
        Scope::AuditRead => Permission::AuditRead,
    }
}

/// Effective permissions: the role's for a session (`None`), scopes ∩ role for a token.
pub fn effective(role: Role, scopes: Option<&[Scope]>) -> BTreeSet<Permission> {
    match scopes {
        None => Permission::ALL
            .iter()
            .copied()
            .filter(|p| role_allows(role, *p))
            .collect(),
        Some(s) => s
            .iter()
            .map(|s| scope_permission(*s))
            .filter(|p| role_allows(role, *p))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_adr_0005() {
        let count = |r| effective(r, None).len();
        assert_eq!(count(Role::Admin), Permission::ALL.len());
        assert_eq!(count(Role::SecurityAnalyst), 16);
        assert_eq!(count(Role::Developer), 12);
        assert_eq!(count(Role::Auditor), 9);
        assert!(!role_allows(Role::Auditor, Permission::AssetsWrite));
        assert!(role_allows(Role::Auditor, Permission::AuditRead));
        assert!(!role_allows(Role::SecurityAnalyst, Permission::AuditRead));
    }

    #[test]
    fn tokens_never_get_admin_permissions() {
        let all = effective(Role::Admin, Some(Scope::ALL));
        assert_eq!(all.len(), Scope::ALL.len());
        for p in [
            Permission::MembersManage,
            Permission::TenantConfigure,
            Permission::TokensManageAll,
            Permission::TokensOwn,
        ] {
            assert!(!all.contains(&p));
        }
        let aud = effective(Role::Auditor, Some(&[Scope::AssetsWrite, Scope::AuditRead]));
        assert_eq!(
            aud.into_iter().collect::<Vec<_>>(),
            vec![Permission::AuditRead]
        );
    }

    #[test]
    fn spellings_round_trip() {
        for s in Scope::ALL {
            assert_eq!(Scope::parse(s.as_str()), Some(*s));
            assert_eq!(scope_permission(*s).as_str(), s.as_str());
        }
        for r in Role::ALL {
            assert_eq!(Role::parse(r.as_str()), Some(*r));
        }
    }
}
