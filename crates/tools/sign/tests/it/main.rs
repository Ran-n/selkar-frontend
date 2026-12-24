/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:28.307791
+ Revised: 	2026/12/24 17:23:36.913844
*/

//! End-to-end tests of the `selkar-sign` command line and of what it writes.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use selkar_sign::{keygen, keys, read_secret, sign_assets, verify_assets};
use selkar_updater::signature::{PublicKey, SecretKey, built_in_keys};
use selkar_updater::{Form, Target, asset_name};
use semver::Version;

const TOOL: &str = env!("CARGO_BIN_EXE_selkar-sign");

fn version() -> Version {
    selkar_updater::current_version()
}

fn asset(folder: &Path, bytes: &[u8]) -> PathBuf {
    let path = folder.join(asset_name(&version(), Target::Windows, Form::Portable));
    std::fs::write(&path, bytes).unwrap();
    path
}

fn key_file(folder: &Path) -> (PathBuf, PublicKey) {
    let path = folder.join("secret.key");
    let printed = keygen(&path).unwrap();
    let public = PublicKey::from_hex(printed.lines().next().unwrap()).unwrap();
    (path, public)
}

#[test]
fn a_generated_key_signs_what_the_updater_and_minisign_accept() {
    let folder = tempfile::tempdir().unwrap();
    let (secret_path, public) = key_file(folder.path());
    let file = asset(folder.path(), b"release bytes");
    let secret = read_secret(secret_path.to_str().unwrap()).unwrap();
    sign_assets(&secret, &[&file], &version()).unwrap();

    assert_eq!(verify_assets(&[&file], &version(), &[public]).unwrap().len(), 1);
    let independent = minisign_verify::PublicKey::from_base64(&public.to_minisign()).unwrap();
    let text = std::fs::read_to_string(format!("{}.minisig", file.display())).unwrap();
    independent
        .verify(
            b"release bytes",
            &minisign_verify::Signature::decode(&text).unwrap(),
            false,
        )
        .unwrap();
}

#[test]
fn verify_names_a_tampered_file() {
    let folder = tempfile::tempdir().unwrap();
    let (secret_path, public) = key_file(folder.path());
    let file = asset(folder.path(), b"release bytes");
    sign_assets(
        &read_secret(secret_path.to_str().unwrap()).unwrap(),
        &[&file],
        &version(),
    )
    .unwrap();
    std::fs::write(&file, b"changed").unwrap();
    assert!(
        verify_assets(&[&file], &version(), &[public])
            .unwrap_err()
            .contains("another version, file or checksum")
    );
}

#[test]
fn the_services_files_are_signed_as_their_own_version() {
    let folder = tempfile::tempdir().unwrap();
    let secret = SecretKey::generate().unwrap();
    let file = folder.path().join("selkar-backend-9.8.7-linux-aarch64-portable");
    std::fs::write(&file, b"service").unwrap();
    sign_assets(&secret, &[&file], &version()).unwrap();
    assert!(verify_assets(&[&file], &version(), &[secret.public()]).is_ok());
    let text = std::fs::read_to_string(format!("{}.minisig", file.display())).unwrap();
    assert!(text.contains("9.8.7"), "signed as another version: {text}");

    let elsewhere = folder.path().join("selkar-backend-9.8.7-linux-mips-portable");
    std::fs::write(&elsewhere, b"service").unwrap();
    assert!(sign_assets(&secret, &[&elsewhere], &version()).is_err());
}

#[test]
fn a_piped_key_signs() {
    let folder = tempfile::tempdir().unwrap();
    let secret = SecretKey::generate().unwrap();
    let file = asset(folder.path(), b"piped");
    let mut child = Command::new(TOOL)
        .args(["sign", "-"])
        .arg(&file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.take().unwrap(), "{}", secret.to_hex()).unwrap();
    assert!(child.wait_with_output().unwrap().status.success());
    assert!(verify_assets(&[&file], &version(), &[secret.public()]).is_ok());
}

#[test]
fn keygen_never_overwrites() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("existing.key");
    std::fs::write(&path, "keep me").unwrap();
    assert!(keygen(&path).unwrap_err().contains("never overwritten"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "keep me");
}

#[test]
fn signing_never_overwrites_a_signature() {
    let folder = tempfile::tempdir().unwrap();
    let secret = SecretKey::generate().unwrap();
    let file = asset(folder.path(), b"signed once");
    let signature = format!("{}.minisig", file.display());
    std::fs::write(&signature, "keep me").unwrap();
    assert!(
        sign_assets(&secret, &[&file], &version())
            .unwrap_err()
            .contains("remove it to sign again")
    );
    assert_eq!(std::fs::read_to_string(&signature).unwrap(), "keep me");
    // A set with one signed file signs none of the others either.
    let setup = folder.path().join(asset_name(&version(), Target::Windows, Form::Setup));
    std::fs::write(&setup, b"not signed yet").unwrap();
    assert!(
        sign_assets(&secret, &[&setup, &file], &version())
            .unwrap_err()
            .contains("remove it to sign again")
    );
    assert!(
        !folder
            .path()
            .join(format!("{}.minisig", setup.file_name().unwrap().to_string_lossy()))
            .exists()
    );
}

#[test]
fn a_set_that_cant_all_be_signed_leaves_no_signature() {
    let folder = tempfile::tempdir().unwrap();
    let secret = SecretKey::generate().unwrap();
    let file = asset(folder.path(), b"readable");
    let signature = format!("{}.minisig", file.display());
    let gone = folder
        .path()
        .join("gone")
        .join(asset_name(&version(), Target::Windows, Form::Setup));
    assert!(
        sign_assets(&secret, &[&file, &gone], &version())
            .unwrap_err()
            .contains("couldn't read")
    );
    assert!(!Path::new(&signature).exists(), "the readable file wasn't signed alone");
    assert!(
        sign_assets(&secret, &[&file, &file], &version())
            .unwrap_err()
            .contains("named twice")
    );
    assert!(!Path::new(&signature).exists());
}

#[test]
fn wrong_inputs_give_a_reason() {
    let folder = tempfile::tempdir().unwrap();
    let (secret_path, _) = key_file(folder.path());
    let secret = read_secret(secret_path.to_str().unwrap()).unwrap();
    let stranger = folder.path().join("other-1.0.0-file");
    std::fs::write(&stranger, b"x").unwrap();
    assert!(
        sign_assets(&secret, &[&stranger], &version())
            .unwrap_err()
            .contains("sign from the release tag's checkout")
    );
    // A name that only starts like a release file isn't one.
    let lookalike = folder
        .path()
        .join(format!("selkar-{}-beta.1-windows-x86_64-portable.exe", version()));
    std::fs::write(&lookalike, b"x").unwrap();
    assert!(
        sign_assets(&secret, &[&lookalike], &version())
            .unwrap_err()
            .contains("sign from the release tag's checkout")
    );
}

#[test]
fn unreadable_inputs_give_a_reason() {
    let folder = tempfile::tempdir().unwrap();
    let (secret_path, _) = key_file(folder.path());
    let secret = read_secret(secret_path.to_str().unwrap()).unwrap();
    let missing = folder
        .path()
        .join("gone")
        .join(asset_name(&version(), Target::Windows, Form::Setup));
    assert!(
        sign_assets(&secret, &[&missing], &version())
            .unwrap_err()
            .contains("couldn't read")
    );
    assert!(
        verify_assets(&[&missing], &version(), &[])
            .unwrap_err()
            .contains("couldn't read")
    );
    let not_a_key = folder.path().join("bad.key");
    std::fs::write(&not_a_key, "hello").unwrap();
    assert!(
        read_secret(not_a_key.to_str().unwrap())
            .err()
            .unwrap()
            .contains("isn't a release secret key")
    );

    let output = Command::new(TOOL).arg("frobnicate").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown command"));
}

#[test]
fn keys_prints_the_built_in_keys_signing_key_first() {
    let printed: Vec<String> = keys().lines().map(str::to_owned).collect();
    let built_in: Vec<String> = built_in_keys().iter().map(PublicKey::to_minisign).collect();
    assert_eq!(printed, built_in);
}

/// The README publishes the keys people check downloads with; it must match the app's.
#[test]
fn the_readme_publishes_the_built_in_keys() {
    let readme = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../README.md"));
    for key in built_in_keys() {
        assert!(
            readme.contains(&key.to_minisign()),
            "the README lacks {}",
            key.to_minisign()
        );
    }
}
