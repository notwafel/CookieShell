use super::*;

fn text(value: &str) -> OwnedValue {
    OwnedValue::try_from(Value::from(value.to_owned())).unwrap()
}

fn boolean(value: bool) -> OwnedValue {
    OwnedValue::try_from(Value::from(value)).unwrap()
}

fn props(pairs: &[(&str, OwnedValue)]) -> HashMap<String, OwnedValue> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect()
}

fn node(id: i32, pairs: &[(&str, OwnedValue)]) -> Node {
    (id, props(pairs))
}

/// Encode a node the way `GetLayout` puts children on the wire:
/// `(i32, a{sv}, av)` where nested children are variants of the same shape.
fn wire(node: Node) -> OwnedValue {
    let (id, mut props) = node;
    let children = props
        .remove("children")
        .and_then(|value| Vec::<OwnedValue>::try_from(value).ok())
        .unwrap_or_default();
    OwnedValue::try_from(Value::from((id, props, children))).unwrap()
}

fn with_children(mut node: Node, children: Vec<Node>) -> Node {
    let children: Vec<OwnedValue> = children.into_iter().map(wire).collect();
    node.1.insert(
        "children".to_owned(),
        OwnedValue::try_from(Value::Array(children.into())).unwrap(),
    );
    node
}

#[test]
fn keeps_rows_separators_and_disabled_state() {
    let rows = flatten(&[
        node(1, &[("label", text("_Open")), ("enabled", boolean(true))]),
        node(2, &[("label", text("Type")), ("enabled", boolean(false))]),
        node(3, &[("type", text("separator"))]),
    ]);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].label, "Open");
    assert!(rows[0].enabled);
    assert_eq!(rows[1].label, "Type");
    assert!(!rows[1].enabled);
    assert!(rows[2].separator);
    assert!(!rows[2].enabled);
}

#[test]
fn drops_hidden_rows() {
    let rows = flatten(&[
        node(1, &[("label", text("Shown")), ("visible", boolean(true))]),
        node(2, &[("label", text("Hidden")), ("visible", boolean(false))]),
    ]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].label, "Shown");
}

#[test]
fn expands_submenus_under_an_inert_group_label() {
    let advanced = node(4, &[("label", text("Advanced"))]);
    let settings = with_children(
        node(
            3,
            &[
                ("label", text("Settings")),
                ("children-display", text("submenu")),
            ],
        ),
        vec![advanced],
    );
    let network = with_children(
        node(
            1,
            &[
                ("label", text("Network")),
                ("children-display", text("submenu")),
            ],
        ),
        vec![node(2, &[("label", text("Enable"))]), settings],
    );

    let rows = flatten(&[network]);
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0].label, "Network");
    assert!(!rows[0].enabled, "group label is inert");
    assert_eq!(rows[0].depth, 0);
    assert_eq!(rows[1].label, "Enable");
    assert_eq!(rows[1].depth, 1);
    assert_eq!(rows[2].label, "Settings");
    assert_eq!(rows[2].depth, 1);
    assert_eq!(rows[3].label, "Advanced");
    assert_eq!(rows[3].depth, 2);
    assert_eq!(rows[3].id, 4, "ids survive the flatten");
}

#[test]
fn an_unlabelled_submenu_only_emits_its_children() {
    let group = with_children(
        node(1, &[("children-display", text("submenu"))]),
        vec![node(2, &[("label", text("Only"))])],
    );
    let rows = flatten(&[group]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].label, "Only");
    assert_eq!(rows[0].depth, 1);
}

#[test]
fn a_submenu_without_children_is_inert() {
    let rows = flatten(&[node(
        1,
        &[
            ("label", text("Broken")),
            ("children-display", text("submenu")),
        ],
    )]);
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].enabled);
}

#[test]
fn flatten_stops_at_the_depth_cap() {
    let mut deep = node(12, &[("label", text("12"))]);
    for id in (1..12).rev() {
        deep = with_children(
            node(
                id,
                &[
                    ("label", text(&format!("{id}"))),
                    ("children-display", text("submenu")),
                ],
            ),
            vec![deep],
        );
    }
    let rows = flatten(&[deep]);
    assert_eq!(rows.last().map(|row| row.depth), Some(MAX_DEPTH));
    assert_eq!(rows.len(), usize::from(MAX_DEPTH) + 1);
}

#[test]
fn strips_mnemonics() {
    assert_eq!(strip_mnemonic("_Open"), "Open");
    assert_eq!(strip_mnemonic("A__B"), "A_B");
    assert_eq!(strip_mnemonic("Plain"), "Plain");
    assert_eq!(strip_mnemonic(""), "");
}
