use color_helper::*;

#[test]
fn hashes_match_vectors() {
    assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn verify_is_exact() {
    assert!(sha1_verify(
        b"abc",
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    ));
    assert!(sha256_verify(
        b"abc",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    ));
    assert!(!sha256_verify(
        b"abcd",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    ));
    assert!(secure_eq("secret", "secret"));
    assert!(!secure_eq("secret", "secreT"));
}

#[test]
fn sanitize_removes_control_characters() {
    assert_eq!(sanitize("\x1b[31mhi\x1b[0m\x00"), "hi");
}
