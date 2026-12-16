// check.exclude skips this file, so it is never the source of a finding.
use sqlx::Pool;

pub fn load() {
    sqlx::query("select 1");
}
