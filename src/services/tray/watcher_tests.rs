use super::*;

fn entry(service: &str) -> (String, String) {
    (service.to_owned(), ITEM_PATH.to_owned())
}

#[test]
fn ownership_accepts_an_owner_or_already_owned_name() {
    assert!(owns_name(Ok(RequestNameReply::PrimaryOwner)).unwrap());
    assert!(owns_name(Ok(RequestNameReply::AlreadyOwner)).unwrap());
}

#[test]
fn a_taken_name_is_not_an_error_and_not_owned() {
    assert!(!owns_name(Ok(RequestNameReply::Exists)).unwrap());
    assert!(!owns_name(Err(zbus::Error::NameTaken)).unwrap());
}

#[test]
fn other_request_name_errors_propagate() {
    assert!(owns_name(Err(zbus::Error::Failure("bus down".to_owned()))).is_err());
}

#[test]
fn retain_keeps_new_and_alive_entries() {
    let alive = [entry("alive")];
    let refs = [entry("alive"), entry("dead")];
    assert!(retained(&entry("alive"), &refs, &alive));
    assert!(!retained(&entry("dead"), &refs, &alive));
    // Registered after the snapshot was taken.
    assert!(retained(&entry("new"), &refs, &alive));
}
