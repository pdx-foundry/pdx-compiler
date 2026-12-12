use pdxscript::{cwt, script};
use script::{Document, Entry, Item, ItemKind, Scalar, Value};
use std::{
    collections::{BTreeMap, HashMap},
    env, fs,
    path::{Path, PathBuf},
    time::Instant,
};

fn entries(items: &[Item]) -> impl Iterator<Item = (&Entry, usize)> {
    items.iter().filter_map(|i| match &i.kind {
        ItemKind::Entry(e) => Some((e, i.span.unwrap().line)),
        _ => None,
    })
}
fn items(e: &Entry) -> &[Item] {
    match &e.value {
        Value::Container(c) => &c.items,
        _ => &[],
    }
}
fn scalar(e: &Entry) -> Option<&str> {
    match &e.value {
        Value::Scalar(Scalar::String { value, .. }) => Some(value),
        Value::Scalar(Scalar::Number { lexeme }) => Some(lexeme),
        Value::Scalar(Scalar::Variable { name }) => Some(name),
        Value::Scalar(Scalar::Bool { value }) => Some(if *value { "yes" } else { "no" }),
        _ => None,
    }
}
fn val<'a>(body: &'a [Item], key: &str) -> Option<&'a str> {
    entries(body)
        .find(|(e, _)| e.key == key)
        .and_then(|(e, _)| scalar(e))
}
fn nodes(n: &cwt::Node) -> &[cwt::Node] {
    match &n.value {
        cwt::Value::Block { nodes, .. } => nodes,
        _ => &[],
    }
}
fn key(n: &cwt::Node) -> &str {
    n.key.as_ref().map_or("", |k| &k.text)
}
fn rhs(n: &cwt::Node) -> &str {
    match &n.value {
        cwt::Value::Scalar(s) => &s.text,
        _ => "{}",
    }
}
fn rule<'a>(ns: &'a [cwt::Node], name: &str) -> &'a cwt::Node {
    ns.iter()
        .find(|n| key(n) == name)
        .unwrap_or_else(|| panic!("missing rule {name}"))
}
fn option<'a>(n: &'a cwt::Node, name: &str) -> Option<&'a str> {
    n.annotations
        .iter()
        .filter(|a| a.hashes == 2)
        .filter_map(|a| a.text.split_once('='))
        .find(|(k, _)| k.trim() == name)
        .map(|(_, v)| v.trim())
}
fn scope_slot<'a>(n: &'a cwt::Node, slot: &str) -> Option<&'a str> {
    option(n, "replace_scopes")?
        .trim_matches(['{', '}'])
        .split_whitespace()
        .collect::<Vec<_>>()
        .chunks(3)
        .find(|p| p[0] == slot)
        .map(|p| p[2])
}
fn load(config: &Path, file: &str) -> Vec<cwt::Node> {
    let d = cwt::parse(&fs::read_to_string(config.join(file)).unwrap(), file);
    for diag in &d.diagnostics {
        assert_eq!(diag.kind, "orphan-annotation", "{file}: {diag:?}");
    }
    d.nodes
}

struct Rules {
    tech: Vec<cwt::Node>,
    events: Vec<cwt::Node>,
    armies: Vec<cwt::Node>,
    economics: Vec<cwt::Node>,
    trigger_scopes: HashMap<String, Vec<String>>,
}
impl Rules {
    fn load(config: &Path) -> Self {
        let mut trigger_scopes = HashMap::<String, Vec<String>>::new();
        for n in load(config, "triggers.cwt") {
            if let (Some(name), Some(scopes)) = (
                key(&n)
                    .strip_prefix("alias[trigger:")
                    .and_then(|s| s.strip_suffix(']')),
                option(&n, "scopes"),
            ) {
                trigger_scopes.entry(name.into()).or_default().extend(
                    scopes
                        .trim_matches(['{', '}'])
                        .split_whitespace()
                        .map(|s| s.trim_matches('"').into()),
                );
            }
        }
        Self {
            tech: load(config, "common/technologies_consolidated.cwt"),
            events: load(config, "events/events.cwt"),
            armies: load(config, "common/armies.cwt"),
            economics: load(config, "common/economic_categories.cwt"),
            trigger_scopes,
        }
    }
}
#[derive(Default)]
struct Report {
    counts: BTreeMap<&'static str, usize>,
    lines: Vec<String>,
}
impl Report {
    fn count(&mut self, k: &'static str) {
        *self.counts.entry(k).or_default() += 1
    }
    fn finding(&mut self, kind: &str, doc: &Document, line: usize, id: &str, message: String) {
        let quoted = message.replace('"', "\"\"");
        self.lines
            .push(format!("{kind}\t{}\t{line}\t{id}\t\"{quoted}\"", doc.file));
    }
}

fn check_tech(r: &Rules, doc: &Document, e: &Entry, line: usize, out: &mut Report) {
    let fields = nodes(rule(&r.tech, "technology"));
    let body = items(e);
    out.count("technologies");
    let uses_inline = entries(body).any(|(e, _)| e.key == "inline_script");
    if uses_inline {
        out.count("technologies_with_inline_fields");
    }
    for k in [
        "area",
        "tier",
        "category",
        "prereqfor_desc",
        "start_tech",
        "is_rare",
        "is_dangerous",
        "is_insight",
    ] {
        let n = rule(fields, k);
        let (min, max) = match option(n, "cardinality") {
            None => (1, 1),
            Some("0..1") => (0, 1),
            other => panic!("unhandled cardinality {other:?}"),
        };
        let found: Vec<_> = entries(body).filter(|(f, _)| f.key == k).collect();
        if found.len() < min && !uses_inline {
            out.finding(
                "missing field",
                doc,
                line,
                &e.key,
                format!("The technology rule requires `{k}`. This definition omits it."),
            );
        }
        for (f, at) in found.iter().skip(max) {
            out.finding(
                "repeated field",
                doc,
                *at,
                &e.key,
                format!(
                    "field `{}` specified more than once\n  {} | first specified here\n  {at} | specified again here",
                    f.key, found[0].1
                ),
            );
        }
        for (f, at) in found {
            if rhs(n) == "{}" && !matches!(f.value, Value::Container(_)) {
                out.finding(
                    "field shape",
                    doc,
                    at,
                    &e.key,
                    format!(
                        "The technology rule expects a block for `{k}`. This value is a scalar."
                    ),
                );
            }
            if rhs(n) == "bool"
                && matches!(
                    f.value,
                    Value::Scalar(Scalar::String { .. } | Scalar::Number { .. })
                        | Value::Container(_)
                )
                && !scalar(f).is_some_and(|v| v.contains('$') || matches!(v, "yes" | "no"))
            {
                out.finding(
                    "field value",
                    doc,
                    at,
                    &e.key,
                    format!("The technology rule expects yes or no for `{k}`."),
                );
            }
        }
    }
    // Only enter trigger clauses that have a declared current scope.
    for (f, _) in
        entries(body).filter(|(f, _)| matches!(f.key.as_str(), "potential" | "starting_potential"))
    {
        let parent = if f.key == "starting_potential" {
            fields
                .iter()
                .filter(|n| key(n) == "subtype[start]")
                .map(nodes)
                .find(|ns| ns.iter().any(|n| key(n) == f.key))
                .unwrap()
        } else {
            fields
        };
        check_triggers(
            r,
            doc,
            &e.key,
            items(f),
            scope_slot(rule(parent, &f.key), "this").unwrap(),
            None,
            out,
        );
    }
}
fn check_triggers(
    r: &Rules,
    doc: &Document,
    id: &str,
    body: &[Item],
    current: &str,
    from_origin: Option<(usize, usize)>,
    out: &mut Report,
) {
    for (f, line) in entries(body) {
        if ["and", "or", "nor", "nand", "not"].contains(&f.key.to_ascii_lowercase().as_str()) {
            check_triggers(r, doc, id, items(f), current, from_origin, out);
            continue;
        }
        let Some(allowed) = r.trigger_scopes.get(&f.key) else {
            continue;
        };
        out.count("trigger_scopes_checked");
        if !allowed.iter().any(|s| {
            s == current || s == "any" || s == "all" || (s == "carrier" && current == "planet")
        }) {
            let expected = allowed
                .iter()
                .map(|scope| format!("`{scope}`"))
                .collect::<Vec<_>>()
                .join(" or ");
            let mut message = format!("mismatched scope for `{}`", f.key);
            if let Some((slot_line, _)) = from_origin {
                message.push_str(&format!("\n  {slot_line} | from = {{"));
            }
            message.push_str(&format!(
                "\n  {line} | expected {expected}, found `{current}`"
            ));
            if let Some((_, rule_line)) = from_origin {
                message.push_str(&format!(
                    "\nnote: the army rule declares `from` as `{current}` (armies.cwt:{rule_line})"
                ));
            }
            out.finding("trigger scope", doc, line, id, message);
        }
    }
}
fn check_army(r: &Rules, doc: &Document, e: &Entry, scope_mode: &str, out: &mut Report) {
    let army = rule(&r.armies, "army");
    let resources = rule(nodes(army), "resources");
    let outer_from = scope_slot(army, "from").unwrap();
    let from_rule_line = army
        .annotations
        .iter()
        .find(|a| {
            a.hashes == 2
                && a.text
                    .split_once('=')
                    .is_some_and(|(k, _)| k.trim() == "replace_scopes")
        })
        .unwrap()
        .span
        .line;
    assert!(scope_slot(resources, "from").is_none());
    for (field, _) in entries(items(e)) {
        if matches!(
            field.key.as_str(),
            "potential" | "potential_country" | "show_tech_unlock_if" | "allow"
        ) {
            let field_rule = rule(nodes(army), &field.key);
            let current = scope_slot(field_rule, "this")
                .or_else(|| scope_slot(army, "this"))
                .unwrap();
            check_triggers(r, doc, &e.key, items(field), current, None, out);
        }
        if field.key != "resources" {
            continue;
        }
        for (cost, _) in entries(items(field)) {
            let Some(template) = r
                .economics
                .iter()
                .find(|n| key(n) == format!("alias[economic_template:{}]", cost.key))
            else {
                continue;
            };
            assert!(option(template, "replace_scopes").is_none());
            let trigger = rule(nodes(template), "trigger");
            assert!(option(trigger, "replace_scopes").is_none());
            for (clause, _) in entries(items(cost)).filter(|(f, _)| f.key == "trigger") {
                for (slot, line) in
                    entries(items(clause)).filter(|(f, _)| f.key.eq_ignore_ascii_case("from"))
                {
                    out.count("omitted_from_uses");
                    if scope_mode != "clear" {
                        let supplied = if scope_mode == "country" {
                            "country"
                        } else {
                            outer_from
                        };
                        let origin = (scope_mode == "keep").then_some((line, from_rule_line));
                        check_triggers(r, doc, &e.key, items(slot), supplied, origin, out);
                    } else {
                        out.finding(
                            "missing scope",
                            doc,
                            line,
                            &e.key,
                            format!(
                                "This army {} trigger uses `from`. The `resources` rule omits it.",
                                cost.key
                            ),
                        );
                    }
                }
            }
        }
    }
}
fn check_event(r: &Rules, doc: &Document, e: &Entry, line: usize, all: bool, out: &mut Report) {
    // Isolate a single discriminating case in CWT declaration order. The first two
    // possible matches here are 'triggered' then 'hidden' (exclude inherited and MTTH).
    let body = items(e);
    let ty = rule(nodes(rule(&r.events, "types")), "type[event]");
    let predicates = nodes(ty);
    let triggered = rule(predicates, "subtype[triggered]");
    let hidden = rule(predicates, "subtype[hidden]");
    assert!(triggered.span.line < hidden.span.line);
    if entries(body).any(|(f, _)| {
        matches!(
            f.key.as_str(),
            "base" | "mean_time_to_happen" | "inline_script"
        )
    }) {
        return;
    }
    if ![triggered, hidden].iter().all(|n| {
        let p = &nodes(n)[0];
        val(body, key(p)) == Some(rhs(p))
    }) {
        return;
    }
    out.count("triggered_hidden_events");
    let event_fields = nodes(rule(&r.events, "event"));
    let branch = rule(
        event_fields,
        if all {
            "subtype[hidden]"
        } else {
            "subtype[!hidden]"
        },
    );
    let title = rule(nodes(branch), "title");
    if option(title, "cardinality").is_none() && !entries(body).any(|(f, _)| f.key == "title") {
        out.finding("subtype title",doc,line,val(body,"id").unwrap_or(&e.key),"The visible-event rule requires a title. This triggered event also declares `hide_window = yes`.".into());
    }
}
fn collect(path: &Path, files: &mut Vec<PathBuf>) {
    if !path.exists() {
        return;
    }
    for p in fs::read_dir(path).unwrap() {
        let p = p.unwrap().path();
        if p.is_dir() {
            collect(&p, files)
        } else if p.extension().is_some_and(|s| s.eq_ignore_ascii_case("txt")) {
            files.push(p)
        }
    }
}
fn peak_mib() -> f64 {
    let mut usage = std::mem::MaybeUninit::uninit();
    // Darwin returns ru_maxrss in bytes. Linux returns KiB.
    let peak = unsafe {
        assert_eq!(libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()), 0);
        usage.assume_init().ru_maxrss
    };
    peak as f64
        / if cfg!(target_os = "macos") {
            1048576.
        } else {
            1024.
        }
}
fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(
        args.len(),
        5,
        "rule-noise-prototype GAME_OR_MOD CONFIG first|all clear|keep|country"
    );
    assert!(
        ["first", "all"].contains(&args[3].as_str())
            && ["clear", "keep", "country"].contains(&args[4].as_str())
    );
    let root = Path::new(&args[1]);
    let rules = Rules::load(Path::new(&args[2]));
    let start = Instant::now();
    let mut files = vec![];
    for dir in ["common", "events"] {
        collect(&root.join(dir), &mut files)
    }
    files.sort();
    let mut index: HashMap<(PathBuf, String), Vec<(usize, usize)>> = HashMap::new();
    let mut selected = vec![];
    let mut parse_time = std::time::Duration::ZERO;
    let mut index_time = std::time::Duration::ZERO;
    let mut failed = 0;
    let mut repairs = 0;
    let mut bytes = 0;
    for (file_id, p) in files.iter().enumerate() {
        let path = p.strip_prefix(root).unwrap();
        let data = fs::read(p).unwrap();
        bytes += data.len();
        let text = String::from_utf8_lossy(&data);
        let t = Instant::now();
        let parsed = script::parse(&text, path.to_str().unwrap());
        parse_time += t.elapsed();
        let doc = match parsed {
            Ok(d) => d,
            Err(e) => {
                failed += 1;
                eprintln!("SKIP {e}");
                continue;
            }
        };
        repairs += doc.diagnostics.len();
        let t = Instant::now();
        let dir = path.parent().unwrap();
        for (e, line) in entries(&doc.items) {
            if !matches!(e.value, Value::Container(_)) || e.key.starts_with('@') {
                continue;
            }
            let name = if dir == Path::new("events") {
                val(items(e), "id").unwrap_or(&e.key)
            } else {
                &e.key
            };
            index
                .entry((dir.to_owned(), name.to_owned()))
                .or_default()
                .push((file_id, line));
        }
        index_time += t.elapsed();
        if ["common/technology", "common/armies", "events"].contains(&dir.to_str().unwrap()) {
            selected.push(doc)
        }
    }
    let ready = start.elapsed();
    let index_peak = peak_mib();
    let t = Instant::now();
    let mut out = Report::default();
    for doc in &selected {
        for (e, line) in entries(&doc.items) {
            if !matches!(e.value, Value::Container(_))
                || e.key.starts_with('@')
                || e.key == "inline_script"
            {
                continue;
            }
            if doc.file.starts_with("events/") {
                check_event(&rules, doc, e, line, args[3] == "all", &mut out)
            } else if doc.file.starts_with("common/armies/") {
                out.count("armies");
                check_army(&rules, doc, e, &args[4], &mut out)
            } else {
                check_tech(&rules, doc, e, line, &mut out)
            }
        }
    }
    let check = t.elapsed();
    let check_peak = peak_mib();
    eprintln!(
        "files={} failed={failed} repairs={repairs} bytes={bytes} keys={} entries={} retained_docs={} parse_ms={:.1} insert_ms={:.1} ready_ms={:.1} check_ms={:.1} index_peak_MiB={:.1} check_peak_MiB={:.1} counts={:?} findings={}",
        files.len(),
        index.len(),
        index.values().map(Vec::len).sum::<usize>(),
        selected.len(),
        parse_time.as_secs_f64() * 1000.,
        index_time.as_secs_f64() * 1000.,
        ready.as_secs_f64() * 1000.,
        check.as_secs_f64() * 1000.,
        index_peak,
        check_peak,
        out.counts,
        out.lines.len()
    );
    for line in out.lines {
        println!("{line}")
    }
}
