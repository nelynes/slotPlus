//! slotPlus (GKD): BasedOS's updates: reading its releases, telling which is newer, and handing
//! one to its basedos-update.
use std::io::{Cursor, Write};
use std::path::Path;

use sha2::Digest;
use slot::update::{
    basedos_newer, basedos_running, basedos_takes, check_basedos_with, clean_basedos,
    install_basedos_with, parse_basedos, sum_of, Kind, Release, UpdateEvent, UpdateFail,
    BASEDOS_LATEST,
};

const GKD: &str = "gkd350hultra";
const NOW: u64 = 4_000_000_000;
const SUM: &str = "8649e020250ad2cb70e79ea61d640f5b34514bf4cb299b9c47148842a6c3589c";
const OTHER_SUM: &str = "f0180f8ad641b87e6711b7acdfaa6b994498c9f5ed51d17e41173caa5de8148d";

fn hex(s: &str) -> [u8; 32] {
    std::array::from_fn(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap())
}

/// One release as GitHub's API gives it, with what slot reads of it.
fn gh(tag: &str, prerelease: bool, digest: &str, sums: bool) -> String {
    let version = tag.trim_start_matches('v');
    let sums = match sums {
        true => r#"{"name": "SHA256SUMS", "size": 900, "digest": null},"#,
        false => "",
    };
    format!(
        r#"{{"tag_name": "{tag}", "draft": false, "prerelease": {prerelease}, "assets": [
  {{"name": "basedos-setup-card-{tag}.zip", "size": 90000000, "digest": null}},
  {sums}
  {{"name": "basedos-{GKD}-{version}.based", "size": 38912000, "digest": {digest}}}
]}}"#
    )
}

fn list(releases: &[String]) -> String {
    format!("[{}]", releases.join(","))
}

fn digest(sum: &str) -> String {
    format!("\"sha256:{sum}\"")
}

/// A check with GitHub answering `releases` and `sums`.
fn check(releases: &str, sums: Result<&str, UpdateFail>, running: &str) -> UpdateEvent {
    check_basedos_with(
        NOW,
        &mut |url| match url {
            BASEDOS_LATEST => Ok(releases.as_bytes().to_vec()),
            _ => {
                assert!(url.ends_with("/SHA256SUMS"), "{url}");
                sums.clone().map(|s| s.as_bytes().to_vec())
            }
        },
        GKD,
        running,
    )
}

#[test]
fn a_newer_release_is_offered_with_its_file_and_its_sum() {
    let json = list(&[gh("v0.0.4", false, &digest(OTHER_SUM), true)]);
    let sums = format!("{OTHER_SUM}  basedos-setup.sh\n{SUM}  basedos-{GKD}-0.0.4.based\n");
    assert_eq!(
        check(&json, Ok(&sums), "0.0.3"),
        UpdateEvent::Available(vec![Release {
            kind: Kind::BasedOs,
            running: "0.0.3".into(),
            version: "0.0.4".into(),
            url: format!("https://github.com/theycallmeboxy/BasedOS/releases/download/v0.0.4/basedos-{GKD}-0.0.4.based"),
            sha256: hex(SUM),
            size: 38_912_000,
        }])
    );
}

#[test]
fn githubs_digest_stands_in_for_a_missing_sum() {
    let json = list(&[gh("v0.0.4", false, &digest(SUM), true)]);
    for sums in [Err(UpdateFail::Offline), Ok("nothing of ours\n")] {
        match check(&json, sums, "0.0.3") {
            UpdateEvent::Available(o) => assert_eq!(o[0].sha256, hex(SUM)),
            e => panic!("{e:?}"),
        }
    }
    // With neither, the file could not be checked, so it isn't offered.
    let bare = list(&[gh("v0.0.4", false, "null", false)]);
    assert_eq!(
        check(&bare, Err(UpdateFail::Offline), "0.0.3"),
        UpdateEvent::Failed(UpdateFail::Bad)
    );
}

#[test]
fn the_same_or_an_older_release_is_up_to_date() {
    let json = list(&[gh("v0.0.3", false, &digest(SUM), true)]);
    let none = || Err(UpdateFail::Offline);
    assert_eq!(check(&json, none(), "0.0.3"), UpdateEvent::UpToDate);
    assert_eq!(check(&json, none(), "0.0.4-pre.1"), UpdateEvent::UpToDate);
    assert_eq!(check("[]", none(), "0.0.3"), UpdateEvent::UpToDate);
}

#[test]
fn an_answer_that_is_no_list_is_a_failed_check() {
    for body in ["<html>", r#"{"message": "Not Found"}"#] {
        assert_eq!(
            check(body, Err(UpdateFail::Offline), "0.0.3"),
            UpdateEvent::Failed(UpdateFail::Bad)
        );
    }
}

#[test]
fn previews_and_drafts_are_left_out_and_the_newest_wins() {
    let draft = gh("v0.0.9", false, "null", true).replace("\"draft\": false", "\"draft\": true");
    let json = list(&[
        gh("v0.0.5-pre.1", true, "null", true),
        draft,
        gh("v0.0.3", false, "null", true),
        gh("v0.0.4", false, "null", true),
    ]);
    let found = parse_basedos(&json, GKD).unwrap().unwrap();
    assert_eq!(found.version, "0.0.4");
}

#[test]
fn a_release_without_this_devices_file_is_passed_over() {
    let other = gh("v0.0.5", false, "null", true).replace(GKD, "gkdpixel2");
    let json = list(&[other, gh("v0.0.4", false, "null", true)]);
    assert_eq!(parse_basedos(&json, GKD).unwrap().unwrap().version, "0.0.4");
}

#[test]
fn a_name_that_leads_off_the_card_is_not_taken() {
    let bad = gh("v0.0.4", false, "null", true)
        .replace(&format!("basedos-{GKD}-0.0.4"), &format!("basedos-{GKD}-/../x"));
    assert_eq!(parse_basedos(&list(&[bad]), GKD).unwrap(), None);
    let tag = gh("v0.0.4", false, "null", true).replace("\"v0.0.4\"", "\"v0/../4\"");
    assert_eq!(parse_basedos(&list(&[tag]), GKD).unwrap(), None);
}

#[test]
fn versions_go_in_basedos_own_order() {
    let order = [
        "0.0.1-pre.8",
        "0.0.1-pre.8.plorpos.1",
        "0.0.1-pre.9",
        "0.0.1-pre.10",
        "0.0.1",
        "0.0.2-pre.1",
        "0.0.2",
        "0.0.10",
        "0.1",
        "1.0.0",
    ];
    for (i, a) in order.iter().enumerate() {
        for (j, b) in order.iter().enumerate() {
            assert_eq!(basedos_newer(a, b), i > j, "{a} over {b}");
        }
    }
    assert!(!basedos_newer("0.1", "0.1.0"));
    assert!(!basedos_newer("junk", "0.0.1"));
}

#[test]
fn the_running_version_comes_from_the_build() {
    let of = |build| basedos_running(Some(build), Some("0.0.1"));
    assert_eq!(of("v0.0.3").as_deref(), Some("0.0.3"));
    assert_eq!(of("v0.0.1-pre.8").as_deref(), Some("0.0.1-pre.8"));
    assert_eq!(of("v0.0.1-pre.9-9-g62e8ebf").as_deref(), Some("0.0.1-pre.9"));
    assert_eq!(
        of("v0.0.1-pre.9-9-g62e8ebf-dirty-202612071937").as_deref(),
        Some("0.0.1-pre.9")
    );
    assert_eq!(of("unknown").as_deref(), Some("0.0.1"));
    assert_eq!(basedos_running(None, Some("0.0.1")).as_deref(), Some("0.0.1"));
    assert_eq!(basedos_running(None, None), None);
}

#[test]
fn a_sum_is_read_by_the_files_whole_name() {
    let sums = format!("{OTHER_SUM}  a.based.old\n{SUM} *a.based\n");
    assert_eq!(sum_of(&sums, "a.based"), Some(hex(SUM)));
    assert_eq!(sum_of(&sums, "b.based"), None);
}

#[test]
fn basedos_word_is_read_from_its_check() {
    assert_eq!(basedos_takes("/mnt/SDCARD/a.based|v0.0.4|new|\n"), Ok(()));
    assert!(basedos_takes("/mnt/SDCARD/a.based|v0.0.4|old|").is_err());
    assert_eq!(
        basedos_takes("/mnt/SDCARD/a.based|v0.0.4|no|made for another stock version"),
        Err("Reason: made for another stock version.".to_string())
    );
    assert!(basedos_takes("").is_err());
}

const NAME: &str = "basedos-gkd350hultra-0.0.4.based";
const BODY: &[u8] = b"based payload";

fn release() -> Release {
    Release {
        kind: Kind::BasedOs,
        running: "0.0.3".into(),
        version: "0.0.4".into(),
        url: format!("https://github.com/theycallmeboxy/BasedOS/releases/download/v0.0.4/{NAME}"),
        sha256: sha2::Sha256::digest(BODY).into(),
        size: BODY.len() as u64,
    }
}

/// An install with `body` downloaded, BasedOS saying `verdict` and taking the request or not.
/// The event, and how many times it was asked to install.
fn install(root: &Path, body: &[u8], verdict: &str, takes: bool) -> (UpdateEvent, usize) {
    let mut asked = 0;
    let event = install_basedos_with(
        root,
        u64::MAX,
        &mut |_, out: &mut dyn Write| {
            slot::update::copy_counted(&mut Cursor::new(body.to_vec()), out, u64::MAX, &mut |_| {})
        },
        &mut |path| {
            assert_eq!(std::fs::read(path).unwrap(), BODY);
            Some(format!("{}|v0.0.4|{verdict}", path.display()))
        },
        &mut || {
            asked += 1;
            takes
        },
        &release(),
    );
    (event, asked)
}

fn files(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn an_install_leaves_the_file_and_asks_once() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(install(d.path(), BODY, "new|", true), (UpdateEvent::Staged, 1));
    assert_eq!(files(d.path()), [NAME]);
}

#[test]
fn a_bad_download_is_never_asked_for_and_leaves_nothing() {
    let d = tempfile::tempdir().unwrap();
    let mut damaged = BODY.to_vec();
    damaged[0] ^= 1;
    for (body, fail) in [
        (&damaged[..], UpdateFail::Checksum),
        (&BODY[..4], UpdateFail::Download),
    ] {
        assert_eq!(
            install(d.path(), body, "new|", true),
            (UpdateEvent::Failed(fail), 0)
        );
        assert!(files(d.path()).is_empty());
    }
}

#[test]
fn a_refused_update_is_removed_with_its_reason() {
    let d = tempfile::tempdir().unwrap();
    let (event, asked) = install(d.path(), BODY, "no|needs a newer BasedOS install", true);
    assert_eq!(
        event,
        UpdateEvent::Failed(UpdateFail::Rejected("Reason: needs a newer BasedOS install.".into()))
    );
    assert_eq!(asked, 0);
    assert!(files(d.path()).is_empty());
    let (event, asked) = install(d.path(), BODY, "new|", false);
    assert!(matches!(event, UpdateEvent::Failed(UpdateFail::Rejected(_))));
    assert_eq!(asked, 1);
    assert!(files(d.path()).is_empty());
}

#[test]
fn a_full_card_fails_before_downloading() {
    let d = tempfile::tempdir().unwrap();
    let event = install_basedos_with(
        d.path(),
        BODY.len() as u64 - 1,
        &mut |_, _: &mut dyn Write| panic!("downloaded"),
        &mut |_| None,
        &mut || true,
        &release(),
    );
    assert_eq!(event, UpdateEvent::Failed(UpdateFail::Space));
}

#[test]
fn only_unfinished_downloads_are_cleaned_up() {
    let d = tempfile::tempdir().unwrap();
    let kept = ["basedos-gkd350hultra-0.0.1.based", "notes.part"];
    for name in kept.iter().chain(&["basedos-gkd350hultra-0.0.4.based.part"]) {
        std::fs::write(d.path().join(name), b"x").unwrap();
    }
    clean_basedos(d.path());
    assert_eq!(files(d.path()), kept);
}
