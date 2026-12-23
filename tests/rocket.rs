use rocket::form::{FromFormField, ValueField};
use rocket::http::uri::fmt::{Path, Query, UriDisplay};
use rocket::request::FromParam;
use rusty_ulid::Ulid;

const VALID_ULID: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";
const INVALID_ULID: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAU";

#[test]
fn test_from_param() {
    let ulid = Ulid::from_param(VALID_ULID).unwrap();
    assert_eq!(VALID_ULID, ulid.to_string());
}

#[test]
fn test_from_param_invalid() {
    assert!(Ulid::from_param(INVALID_ULID).is_err());
}

#[test]
fn test_from_value() {
    let field = ValueField::from(("id", VALID_ULID));
    let ulid = Ulid::from_value(field).unwrap();
    assert_eq!(VALID_ULID, ulid.to_string());
}

#[test]
fn test_from_value_invalid() {
    let field = ValueField::from(("id", INVALID_ULID));
    assert!(Ulid::from_value(field).is_err());
}

#[test]
fn test_uri_display() {
    let ulid = VALID_ULID.parse::<Ulid>().unwrap();
    assert_eq!(VALID_ULID, (&ulid as &dyn UriDisplay<Path>).to_string());
    assert_eq!(VALID_ULID, (&ulid as &dyn UriDisplay<Query>).to_string());
}
