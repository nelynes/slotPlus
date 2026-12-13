use std::path::Path;

const RELEASE: &str = "/etc/baseos-release";

/// BasedOS's name for the GKD 350H Ultra in `BASEOS_TARGET`.
pub const GKD_TARGET: &str = "gkd350hultra";

/// Whether this is the GKD 350H Ultra on BasedOS.
pub fn is_gkd() -> bool {
    var("BASEOS_TARGET").as_deref() == Some(GKD_TARGET)
}

pub fn var(key: &str) -> Option<String> {
    var_in(key, std::env::var(key).ok(), Path::new(RELEASE))
}

pub fn var_in(key: &str, env: Option<String>, release: &Path) -> Option<String> {
    env.or_else(|| lookup(&std::fs::read_to_string(release).ok()?, key))
}

pub fn lookup(release: &str, key: &str) -> Option<String> {
    release.lines().find_map(|line| {
        let (k, v) = line.trim().split_once('=')?;
        (k == key).then(|| v.trim_matches('"').to_string())
    })
}

/// slotPlus (GKD): the shelf shows its carts a quarter larger than life on the tall screen.
pub const GKD_SHELF_ZOOM: f32 = 1.25;
