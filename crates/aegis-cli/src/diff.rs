//! `atlas diff` (ADR 0007 step 2).

use std::path::Path;

use crate::Fail;

pub(crate) fn run(_old: &Path, _new: &Path) -> Result<(), Fail> {
    Err(Fail::runtime("not yet implemented"))
}
