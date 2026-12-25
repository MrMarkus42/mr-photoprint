//! Tests for the updater: versions, the release list, and above all the signature checks
//! (update.rs). Test keys are made here with the same format minisign uses.

use super::*;
use blake2::{Blake2b512, Digest};
use ed25519_dalek::{Signer, SigningKey};

fn b64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                s.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

struct Key {
    sk: SigningKey,
    id: [u8; 8],
}

impl Key {
    fn new(seed: u8) -> Key {
        Key { sk: SigningKey::from_bytes(&[seed; 32]), id: [seed, 1, 2, 3, 4, 5, 6, 7] }
    }
    fn public(&self) -> String {
        let mut b = b"Ed".to_vec();
        b.extend_from_slice(&self.id);
        b.extend_from_slice(self.sk.verifying_key().as_bytes());
        format!("untrusted comment: minisign public key\n{}\n", b64(&b))
    }
    /// A pre-hashed minisign signature with the given trusted comment.
    fn sign(&self, data: &[u8], trusted: &str) -> String {
        let hash = Blake2b512::digest(data);
        let sig = self.sk.sign(&hash).to_bytes();
        let mut line = b"ED".to_vec();
        line.extend_from_slice(&self.id);
        line.extend_from_slice(&sig);
        let mut global = sig.to_vec();
        global.extend_from_slice(trusted.as_bytes());
        let gsig = self.sk.sign(&global).to_bytes();
        format!("untrusted comment: signature\n{}\ntrusted comment: {trusted}\n{}\n", b64(&line), b64(&gsig))
    }
}

const V: Version = Version(1, 2, 0);

/// What this system's update file is called, in the release and in its signature.
static INST: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| installer_name(V));
static SIG: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| format!("{}.minisig", *INST));
fn kind(v: &str) -> String {
    format!("{SETUP_KIND} {v}")
}

#[test]
fn good_signature_is_accepted() {
    let k = Key::new(7);
    let data = b"MZ pretend installer";
    let sig = k.sign(data, &kind("1.2.0"));
    assert_eq!(verify_with(&k.public(), data, &sig, SETUP_KIND, V), Ok(()));
    // Windows line endings in the .minisig don't matter.
    assert_eq!(verify_with(&k.public(), data, &sig.replace('\n', "\r\n"), SETUP_KIND, V), Ok(()));
}

#[test]
fn changed_file_is_refused() {
    let k = Key::new(7);
    let sig = k.sign(b"MZ pretend installer", &kind("1.2.0"));
    assert!(verify_with(&k.public(), b"MZ pretend installer!", &sig, SETUP_KIND, V).is_err());
    assert!(verify_with(&k.public(), b"", &sig, SETUP_KIND, V).is_err());
}

#[test]
fn signature_from_another_key_is_refused() {
    let mine = Key::new(7);
    let attacker = Key::new(9);
    let data = b"MZ evil installer";
    let sig = attacker.sign(data, &kind("1.2.0"));
    assert!(verify_with(&mine.public(), data, &sig, SETUP_KIND, V).is_err());
    // Same key id, different key: still refused.
    let forged = Key { sk: SigningKey::from_bytes(&[9; 32]), id: mine.id };
    let sig = forged.sign(data, &kind("1.2.0"));
    assert!(verify_with(&mine.public(), data, &sig, SETUP_KIND, V).is_err());
}

#[test]
fn old_or_other_signed_file_cannot_pose_as_the_update() {
    let k = Key::new(7);
    let data = b"MZ genuine but old installer";
    // A genuinely signed 1.1.0 installer offered as 1.2.0:
    let sig = k.sign(data, &kind("1.1.0"));
    assert!(verify_with(&k.public(), data, &sig, SETUP_KIND, V).is_err());
    // A different kind of file:
    let sig = k.sign(data, "mr-photoprint-portable 1.2.0");
    assert!(verify_with(&k.public(), data, &sig, SETUP_KIND, V).is_err());
    // Trusted comment changed after signing:
    let sig = k.sign(data, &kind("1.1.0")).replace(&format!("trusted comment: {}", kind("1.1.0")), &format!("trusted comment: {}", kind("1.2.0")));
    assert!(verify_with(&k.public(), data, &sig, SETUP_KIND, V).is_err());
}

#[test]
fn legacy_unhashed_signatures_are_refused() {
    let k = Key::new(7);
    let data = b"MZ installer";
    let sig = k.sk.sign(data).to_bytes();
    let mut line = b"Ed".to_vec();
    line.extend_from_slice(&k.id);
    line.extend_from_slice(&sig);
    let trusted = &kind("1.2.0");
    let mut global = sig.to_vec();
    global.extend_from_slice(trusted.as_bytes());
    let text = format!("untrusted comment: x\n{}\ntrusted comment: {trusted}\n{}\n", b64(&line), b64(&k.sk.sign(&global).to_bytes()));
    assert!(verify_with(&k.public(), data, &text, SETUP_KIND, V).is_err());
}

#[test]
fn broken_signatures_and_keys_are_refused() {
    let k = Key::new(7);
    for bad in ["", "garbage", "untrusted comment: x\n!!!\ntrusted comment: y\n!!!\n"] {
        assert!(verify_with(&k.public(), b"x", bad, SETUP_KIND, V).is_err());
    }
    let sig = k.sign(b"x", &kind("1.2.0"));
    assert!(verify_with("", b"x", &sig, SETUP_KIND, V).is_err());
    assert!(verify_with("not a key", b"x", &sig, SETUP_KIND, V).is_err());
}

#[test]
fn the_built_in_key_is_a_real_key_or_disables_updates() {
    // Either the release key is set up, or no update can ever pass.
    if !key_configured() {
        let k = Key::new(7);
        let sig = k.sign(b"x", &kind("1.2.0"));
        assert!(verify(b"x", &sig, SETUP_KIND, V).is_err());
    }
}

#[test]
fn versions_compare_by_number() {
    assert_eq!(Version::parse("v1.2.3"), Some(Version(1, 2, 3)));
    assert_eq!(Version::parse(" 10.0.0 "), Some(Version(10, 0, 0)));
    assert!(Version(1, 10, 0) > Version(1, 9, 9));
    assert!(Version(2, 0, 0) > Version(1, 99, 99));
    for bad in ["", "1", "1.2", "1.2.3.4", "1.2.x", "1.2.3-beta", "v", "-1.2.3", "1..3", "1.2.9999999"] {
        assert_eq!(Version::parse(bad), None, "{bad}");
    }
    assert_eq!(Version::current().to_string(), env!("CARGO_PKG_VERSION"));
}

fn release_json(tag: &str, assets: &[(&str, &str)], extra: &str) -> Vec<u8> {
    let a: Vec<String> = assets.iter().map(|(n, u)| format!(r#"{{"name":"{n}","browser_download_url":"{u}","size":1234}}"#)).collect();
    format!(r#"{{"tag_name":"{tag}","body":"Neu / New","html_url":"{REPO_URL}/releases/tag/{tag}","assets":[{}]{extra}}}"#, a.join(",")).into_bytes()
}

fn dl(name: &str) -> String {
    format!("https://github.com/{REPO}/releases/download/v1.2.0/{name}")
}

#[test]
fn newer_release_with_signed_installer_is_found() {
    let (i, s) = (dl(&INST), dl(&SIG));
    let json = release_json("v1.2.0", &[(INST.as_str(), &i), (SIG.as_str(), &s)], "");
    let r = parse_latest(&json, Version(1, 0, 0)).unwrap().unwrap();
    assert_eq!(r.version, V);
    assert_eq!((r.installer_url, r.signature_url, r.size), (i, s, 1234));
    assert_eq!(r.notes, "Neu / New");
    assert!(r.page.starts_with(REPO_URL));
}

#[test]
fn releases_that_are_not_offered() {
    let (i, s) = (dl(&INST), dl(&SIG));
    let both = [(INST.as_str(), i.as_str()), (SIG.as_str(), s.as_str())];
    let none = |json: Vec<u8>, cur| parse_latest(&json, cur).unwrap().is_none();
    assert!(none(release_json("v1.2.0", &both, ""), Version(1, 2, 0)), "same version");
    assert!(none(release_json("v1.2.0", &both, ""), Version(1, 3, 0)), "older than running");
    assert!(none(release_json("v1.2.0", &both, r#","prerelease":true"#), Version(1, 0, 0)));
    assert!(none(release_json("v1.2.0", &both, r#","draft":true"#), Version(1, 0, 0)));
    assert!(none(release_json("v1.2.0", &both[..1], ""), Version(1, 0, 0)), "no signature");
    assert!(none(release_json("nightly", &both, ""), Version(1, 0, 0)));
    // Files somewhere else than this project's releases are ignored.
    let evil = [(INST.as_str(), "https://evil.example/MrPhotoPrint-Setup-1.2.0.exe"), both[1]];
    assert!(none(release_json("v1.2.0", &evil, ""), Version(1, 0, 0)));
    let other_repo = [(INST.as_str(), "https://github.com/someone/else/releases/download/v1.2.0/MrPhotoPrint-Setup-1.2.0.exe"), both[1]];
    assert!(none(release_json("v1.2.0", &other_repo, ""), Version(1, 0, 0)));
    assert!(parse_latest(b"<html>", Version(1, 0, 0)).is_err());
}

#[test]
fn release_urls_are_checked() {
    assert!(is_release_url(&dl("a.exe")));
    for bad in [
        "http://github.com/MrMarkus42/mr-photoprint/releases/download/v1/a.exe".to_string(),
        format!("https://github.com/{REPO}/releases/download/../../x"),
        format!("https://github.com/{REPO}/releases/download/v1/a.exe?x=1"),
        format!("https://github.com/{REPO}/releases/download/v1/a.exe@evil.example"),
        format!("https://github.com.evil.example/{REPO}/releases/download/v1/a.exe"),
    ] {
        assert!(!is_release_url(&bad), "{bad}");
    }
}

#[test]
fn check_is_due_by_frequency() {
    let mut p = UpdatePrefs { check: CheckFreq::Daily, last_check: 1_000_000, ..Default::default() };
    assert!(!p.due(1_000_000 + 3600));
    assert!(p.due(1_000_000 + 86_400));
    assert!(p.due(10), "clock went backwards");
    p.check = CheckFreq::Weekly;
    assert!(!p.due(1_000_000 + 86_400 * 3));
    p.check = CheckFreq::Startup;
    assert!(p.due(1_000_000));
    p.check = CheckFreq::Never;
    assert!(!p.due(u64::MAX));
    assert_eq!(UpdatePrefs::default().check, CheckFreq::Never, "nothing goes online until the person agrees");
}

#[test]
fn http_refuses_plain_http_and_odd_hosts() {
    let mut nop = |_: u64, _: u64| {};
    assert!(http::get("http://github.com/", 10, &mut nop).is_err());
    assert!(http::get("https://user@github.com/", 10, &mut nop).is_err());
    assert!(http::get("https://github.com:8080/", 10, &mut nop).is_err());
    assert!(http::get("ftp://x/", 10, &mut nop).is_err());
}

#[test]
fn portable_copy_never_installs() {
    // The test program has no uninstaller next to it, so it counts as portable.
    assert_eq!(install_kind(), Install::Portable);
    assert!(install(Path::new("nothing.exe"), "", V, false).is_err());
}

/// Talks to the real GitHub (run by hand with `MRPP_LIVE_TESTS=1`: `cargo test live_ -- --ignored`).
#[test]
#[ignore]
fn live_github_answers() {
    let mut nop = |_: u64, _: u64| {};
    let body = http::get("https://api.github.com/repos/rust-lang/rust/releases/latest", MAX_LIST, &mut nop).expect("GitHub reachable");
    let r: GhRelease = serde_json::from_slice(&body).expect("release JSON");
    assert!(Version::parse(&r.tag_name).is_some(), "{}", r.tag_name);
    // This project's own release list (404 until the first release is published).
    match http::get(&format!("https://api.github.com/repos/{REPO}/releases/latest"), MAX_LIST, &mut nop) {
        Ok(b) => println!("own release list: {} bytes", b.len()),
        Err(e) => println!("own release list: {e}"),
    }
}

/// A real download with GitHub's redirect, checked against a real minisign signature: minisign's
/// own release, signed with its author's published key (run by hand, like the test above).
#[test]
#[ignore]
fn live_real_minisign_signature() {
    const MINISIGN_KEY: &str = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
    let mut nop = |_: u64, _: u64| {};
    let body = http::get("https://api.github.com/repos/jedisct1/minisign/releases/latest", MAX_LIST, &mut nop).unwrap();
    let r: GhRelease = serde_json::from_slice(&body).unwrap();
    let zip = r.assets.iter().find(|a| a.name.ends_with("win64.zip")).expect("win64 zip");
    let sig = r.assets.iter().find(|a| a.name == format!("{}.minisig", zip.name)).expect("its signature");
    let data = http::get(&zip.browser_download_url, MAX_INSTALLER, &mut nop).expect("download follows the redirect");
    let sig_text = String::from_utf8(http::get(&sig.browser_download_url, MAX_SIG, &mut nop).unwrap()).unwrap();
    let pk = minisign_verify::PublicKey::from_base64(MINISIGN_KEY).unwrap();
    let s = minisign_verify::Signature::decode(&sig_text).unwrap();
    pk.verify(&data, &s, false).expect("genuine file verifies");
    let mut bad = data.clone();
    bad[data.len() / 2] ^= 1;
    assert!(pk.verify(&bad, &s, false).is_err(), "one changed bit is caught");
    println!("{} ({} bytes) verified: {}", zip.name, data.len(), s.trusted_comment());
}

#[test]
fn release_key_is_set_up() {
    assert!(key_configured(), "keys/update-key.pub must hold the real release key");
}

/// The real update path against the published release, as an older version would see it
/// (run by hand with `MRPP_LIVE_TESTS=1`: `cargo test live_own_release -- --ignored --nocapture`).
#[test]
#[ignore]
fn live_own_release_verifies() {
    let mut nop = |_: u64, _: u64| {};
    let body = http::get(&format!("https://api.github.com/repos/{REPO}/releases/latest"), MAX_LIST, &mut nop).unwrap();
    let r = parse_latest(&body, Version(0, 9, 0)).unwrap().expect("a newer signed release");
    let sig = String::from_utf8(http::get(&r.signature_url, MAX_SIG, &mut nop).unwrap()).unwrap();
    let data = http::get(&r.installer_url, MAX_INSTALLER, &mut nop).unwrap();
    verify(&data, &sig, SETUP_KIND, r.version).expect("genuine release verifies with the built-in key");
    // The same file must not pass as another version or kind.
    assert!(verify(&data, &sig, SETUP_KIND, Version(9, 9, 9)).is_err());
    assert!(verify(&data, &sig, "mr-photoprint-portable", r.version).is_err());
    let mut bad = data.clone();
    bad[1000] ^= 1;
    assert!(verify(&bad, &sig, SETUP_KIND, r.version).is_err());
    println!("release {} ({} bytes) verified; current build {} sees no update: {:?}", r.version, data.len(), Version::current(), parse_latest(&body, Version::current()).unwrap().map(|r| r.version));
}

#[test]
fn install_folder_is_compared_whatever_its_spelling() {
    assert!(same_dir(r"D:\Apps\Mr. PhotoPrint\", r"d:\apps\mr. photoprint"));
    assert!(same_dir("D:/Apps/X", r"D:\Apps\X"));
    assert!(!same_dir(r"D:\Apps\X", r"D:\Apps\X2"));
    assert!(!same_dir("", ""), "a missing registry value matches nothing");
}

#[cfg(target_os = "macos")]
mod mac {
    use super::*;

    fn app(dir: &Path, content: &str) -> PathBuf {
        let app = dir.join("Mr. PhotoPrint.app");
        let bin = app.join("Contents").join("MacOS");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("MrPhotoPrint"), content).unwrap();
        app
    }

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join("mrphotoprint-tests").join(name);
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn only_a_real_app_bundle_is_replaced() {
        let of = |s: &str| sys::bundle_of(Path::new(s));
        assert_eq!(of("/Applications/Mr. PhotoPrint.app/Contents/MacOS/MrPhotoPrint"), Some("/Applications/Mr. PhotoPrint.app".into()));
        assert_eq!(of("/Users/x/target/release/MrPhotoPrint"), None);
        assert_eq!(of("/private/var/folders/a/AppTranslocation/B/d/Mr. PhotoPrint.app/Contents/MacOS/MrPhotoPrint"), None);
    }

    #[test]
    fn update_swaps_the_program_and_leaves_nothing_behind() {
        let d = folder("mac-update");
        let installed = app(&d.join("Programme"), "old");
        let new = app(&d.join("build"), "new");
        let zip = d.join("u.zip");
        assert!(std::process::Command::new("/usr/bin/ditto").args(["-c", "-k", "--keepParent"]).arg(&new).arg(&zip).status().unwrap().success());
        sys::replace(&installed, &std::fs::read(&zip).unwrap()).unwrap();
        assert_eq!(std::fs::read_to_string(installed.join("Contents/MacOS/MrPhotoPrint")).unwrap(), "new");
        assert_eq!(std::fs::read_dir(d.join("Programme")).unwrap().count(), 1);
    }

    #[test]
    fn a_broken_update_keeps_the_old_program() {
        let d = folder("mac-update-broken");
        let installed = app(&d, "old");
        assert!(sys::replace(&installed, b"PK\x03\x04 not really a zip").is_err());
        assert_eq!(std::fs::read_to_string(installed.join("Contents/MacOS/MrPhotoPrint")).unwrap(), "old");
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
    }
}
