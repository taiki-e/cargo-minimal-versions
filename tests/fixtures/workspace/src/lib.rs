// SPDX-License-Identifier: Apache-2.0 OR MIT

#[test]
fn local_and_dev_dependencies() {
    assert_eq!(semver::Version::parse(itoa::LOCAL_VERSION).unwrap().patch, 99);
}
