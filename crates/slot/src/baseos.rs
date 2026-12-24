use std::path::Path;

const RELEASE: &str = "/etc/baseos-release";

/// BasedOS's own release file, from 0.0.1-pre.10 on. Before that it used BaseOS's name.
const BASEDOS_RELEASE: &str = "/etc/basedos-release";

/// BasedOS's name for the GKD 350H Ultra in `BASEOS_TARGET`.
pub const GKD_TARGET: &str = "gkd350hultra";

/// Whether this is the GKD 350H Ultra on BasedOS.
pub fn is_gkd() -> bool {
    var("BASEOS_TARGET").as_deref() == Some(GKD_TARGET)
}

/// slotPlus (GKD): the version of BasedOS that is running, a preview's in full.
pub fn basedos_running() -> Option<String> {
    crate::update::basedos_running(
        var("BASEOS_BUILD").as_deref(),
        var("BASEOS_VERSION").as_deref(),
    )
}

/// A key of the system's release, by BaseOS's name for it, whichever name the system uses.
pub fn var(key: &str) -> Option<String> {
    let env = std::env::var(key)
        .ok()
        .or_else(|| std::env::var(basedos_key(key)?).ok());
    var_in(key, env, Path::new(RELEASE)).or_else(|| var_in(key, None, Path::new(BASEDOS_RELEASE)))
}

/// Newer BasedOS's name for one of BaseOS's keys: `BASEDOS_TARGET` for `BASEOS_TARGET`.
fn basedos_key(key: &str) -> Option<String> {
    Some(format!("BASEDOS_{}", key.strip_prefix("BASEOS_")?))
}

pub fn var_in(key: &str, env: Option<String>, release: &Path) -> Option<String> {
    env.or_else(|| lookup(&std::fs::read_to_string(release).ok()?, key))
}

/// `key` in a release file, or BasedOS's name for it.
pub fn lookup(release: &str, key: &str) -> Option<String> {
    line(release, key).or_else(|| line(release, &basedos_key(key)?))
}

fn line(release: &str, key: &str) -> Option<String> {
    release.lines().find_map(|line| {
        let (k, v) = line.trim().split_once('=')?;
        (k == key).then(|| v.trim_matches('"').to_string())
    })
}

/// slotPlus (GKD): the shelf shows its carts a quarter larger than life on the tall screen.
pub const GKD_SHELF_ZOOM: f32 = 1.25;
