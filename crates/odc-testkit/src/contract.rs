//! The D-Bus contract as the tests read it (`docs/spec/dbus.md`; owner, 2026-10-27, solution
//! review P4-04): the document's XML, what a bus serves at a path, and each interface's members
//! in a form two documents can be compared in. The service's own tests and the settings app's
//! fake service are both checked against the document with these, so neither can drift from it.

use std::collections::HashMap;
use std::fs;

use zbus::Connection;

/// `docs/spec/dbus.md`, the contract document.
pub fn dbus_md() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/spec/dbus.md");
    fs::read_to_string(path).expect("docs/spec/dbus.md")
}

/// What the service's name serves at `path` on `conn`'s bus: its introspection document.
pub async fn introspect(conn: &Connection, path: &str) -> String {
    zbus::fdo::IntrospectableProxy::builder(conn)
        .destination(odc_ipc::BUS_NAME)
        .path(path)
        .build()
        .await
        .expect("a proxy")
        .introspect()
        .await
        .expect("the introspection")
}

/// The members of `interface` in an introspection document, each on one line with its
/// arguments, sorted: `<x/>` and `<x></x>` alike, whitespace and attribute order ignored.
pub fn members(xml: &str, interface: &str) -> Vec<String> {
    let start = xml
        .find(&format!("<interface name=\"{interface}\">"))
        .unwrap_or_else(|| panic!("{interface} in {xml}"));
    let body = &xml[start..];
    let body = &body[..body.find("</interface>").expect("the interface's end")];
    let mut members = Vec::new();
    let mut current: Option<String> = None;
    for tag in body.split('<').skip(1) {
        let tag = tag.split('>').next().expect("a tag").trim();
        let closing = tag.starts_with('/');
        let empty = tag.ends_with('/');
        let tag = tag.trim_matches('/').trim();
        let (name, rest) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let attributes: HashMap<&str, &str> = rest
            .split('"')
            .collect::<Vec<_>>()
            .chunks(2)
            .filter_map(|pair| match pair {
                [key, value] => Some((key.trim().trim_end_matches('='), *value)),
                _ => None,
            })
            .collect();
        match (name, closing) {
            ("method" | "signal" | "property", false) => {
                let line = format!("{name} {}", attributes["name"]);
                if empty {
                    members.push(line);
                } else {
                    current = Some(line);
                }
            }
            ("method" | "signal" | "property", true) => members.extend(current.take()),
            ("arg", _) => {
                let line = current.as_mut().expect("an argument inside a member");
                line.push_str(&format!(
                    " [{} {} {}]",
                    attributes.get("direction").unwrap_or(&"-"),
                    attributes.get("name").unwrap_or(&"-"),
                    attributes["type"]
                ));
            }
            (other, _) => assert!(
                matches!(other, "interface" | "!--"),
                "an unexpected element {other} in {interface}"
            ),
        }
    }
    members.sort();
    members
}
