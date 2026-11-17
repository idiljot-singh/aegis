//! `rules sheet`: the review sheet skeleton (Part D3).

use std::path::Path;

use crate::Fail;

pub(crate) fn write(_dir: &Path, _since: Option<&Path>, _out: &Path) -> Result<(), Fail> {
    Err(Fail::runtime("not yet implemented"))
}
