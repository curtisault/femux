//! REQ-ARCH-*, REQ-BUILD-*: checks on the workspace itself, plus client restarts.

use std::path::PathBuf;
use std::time::Duration;

use femux_proto::msg::*;
use femux_test::Harness;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(p: &str) -> String {
    std::fs::read_to_string(root().join(p)).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// Every feature spec under `spec/`, joined: one directory per area, one file per feature.
fn feature_specs() -> String {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root().join("spec"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir() && !p.ends_with("adr") && !p.ends_with("design"))
        .flat_map(|d| std::fs::read_dir(d).unwrap())
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Dependency names in a manifest's [dependencies] table.
fn deps(manifest: &str) -> Vec<String> {
    let text = read(manifest);
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[dependencies]";
            continue;
        }
        if inside
            && let Some((k, _)) = line.split_once('=')
            && !k.trim().starts_with('#')
        {
            out.push(k.trim().to_owned());
        }
    }
    out
}

const UI_LIBS: &[&str] = &[
    "termwiz",
    "crossterm",
    "ratatui",
    "termion",
    "tui",
    "vt100",
    "notify-rust",
    "cursive",
];

/// Every file under `dir`, folders included.
fn rust_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(rust_files(&p));
        } else {
            out.push(p);
        }
    }
    out
}

#[test]
fn arch_001_daemon_has_no_ui_dependencies() {
    let d = deps("crates/femux-daemon/Cargo.toml");
    assert!(d.contains(&"femux-proto".to_owned()));
    for lib in UI_LIBS {
        assert!(!d.iter().any(|x| x == lib), "femux-daemon depends on {lib}");
    }
    // Code only: the docs say what the daemon does not contain.
    let src: String = rust_files(&root().join("crates/femux-daemon/src"))
        .iter()
        .flat_map(|p| {
            std::fs::read_to_string(p)
                .unwrap()
                .lines()
                .filter(|l| !l.trim_start().starts_with("//"))
                .map(|l| format!("{l}\n"))
                .collect::<Vec<_>>()
        })
        .collect();
    for word in ["keybind", "theme", "agent.state"] {
        assert!(!src.contains(word), "daemon source mentions {word}");
    }
}

fn plugin_dirs() -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(root().join("crates/plugins"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    out.sort();
    out
}

#[test]
fn arch_002_clients_and_plugins_use_the_protocol_only() {
    let mut manifests = vec![
        "crates/femux-client/Cargo.toml".to_owned(),
        "crates/femux-plugin/Cargo.toml".to_owned(),
    ];
    for p in plugin_dirs() {
        manifests.push(format!("crates/plugins/{p}/Cargo.toml"));
    }
    for m in manifests {
        let d = deps(&m);
        for forbidden in ["femux-daemon", "femux-vt"] {
            assert!(
                !d.iter().any(|x| x == forbidden),
                "{m} depends on {forbidden}"
            );
        }
    }
}

/// REQ-PLUG-001: one crate per plugin under crates/plugins, one Cargo feature each in the
/// `femux` binary, all on by default.
#[test]
fn plug_001_plugins_are_feature_gated_crates() {
    let cli = read("crates/femux-cli/Cargo.toml");
    let plugins = plugin_dirs();
    assert!(!plugins.is_empty());
    let default_line = cli
        .lines()
        .find(|l| l.starts_with("default = ["))
        .expect("femux-cli has a default feature list");
    for p in &plugins {
        assert!(
            cli.contains(&format!("{p} = [\"dep:femux-plugin-{p}\"]")),
            "no feature for plugin {p}"
        );
        assert!(
            default_line.contains(&format!("\"{p}\"")),
            "{p} is off by default"
        );
        assert!(
            cli.contains(&format!(
                "femux-plugin-{p} = {{ path = \"../plugins/{p}\", optional = true }}"
            )),
            "{p} is not an optional dependency"
        );
        assert!(
            read(&format!("crates/plugins/{p}/src/lib.rs")).contains("pub fn plugin() -> "),
            "{p} exports plugin()"
        );
    }
    // Runtime activation is by name from `[plugins] enabled`.
    let example = read("spec/config.example.toml");
    assert!(example.contains("[plugins]") && example.contains("enabled = ["));
}

/// REQ-PLUG-003: plugin crates reach the core through femux-plugin / femux-proto only. The
/// femux-config parser is allowed: it reads files and talks to nothing.
#[test]
fn plug_003_plugins_depend_on_the_protocol_crates_only() {
    for p in plugin_dirs() {
        let d = deps(&format!("crates/plugins/{p}/Cargo.toml"));
        for dep in d.iter().filter(|d| d.starts_with("femux-")) {
            assert!(
                matches!(
                    dep.as_str(),
                    "femux-plugin" | "femux-proto" | "femux-config"
                ),
                "plugin {p} depends on {dep}"
            );
        }
    }
    let config = deps("crates/femux-config/Cargo.toml");
    assert!(
        config.iter().all(|d| !d.starts_with("femux-")),
        "femux-config depends on nothing of femux: {config:?}"
    );
}

/// REQ-PLUG-004: the built-in list, and each crate's version is its milestone.
#[test]
fn plug_004_built_in_list_matches_crates_and_milestones() {
    let mut listed: Vec<String> = femux_plugin::BUILT_IN
        .iter()
        .map(|(n, _)| n.to_string())
        .collect();
    listed.sort();
    assert_eq!(listed, plugin_dirs());
    for (name, milestone) in femux_plugin::BUILT_IN {
        let manifest = read(&format!("crates/plugins/{name}/Cargo.toml"));
        assert!(
            manifest.contains(&format!("version = \"{milestone}.0\"")),
            "{name} is versioned {milestone}.0"
        );
    }
    let spec = read("spec/plugins/plugin-model.md");
    for (name, milestone) in femux_plugin::BUILT_IN {
        assert!(
            spec.contains(&format!("`{name}` ({milestone})")),
            "SPEC §8 lists {name} ({milestone})"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn arch_003_client_restart_keeps_panes() {
    let h = Harness::start();
    let mut c = h.client().await;
    c.call(SessionCreate {
        name: "s".into(),
        root: None,
        file: None,
    })
    .await
    .unwrap();
    let pane = c.attach("s", 80, 24).await.snapshot.tabs[0].focus.clone();
    c.wait_text(&pane, "$").await;
    c.type_text(&pane, "sleep 300\n").await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let before = c
        .call(PaneInfo {
            pane_id: pane.clone(),
        })
        .await
        .unwrap();
    assert_eq!(before.fg_cmd, "sleep");
    drop(c); // the client goes away without detaching
    tokio::time::sleep(Duration::from_millis(300)).await;
    let mut c = h.client().await;
    let after = c
        .call(PaneInfo {
            pane_id: pane.clone(),
        })
        .await
        .unwrap();
    assert_eq!(
        (after.fg_pid, after.fg_cmd.as_str()),
        (before.fg_pid, "sleep")
    );
    assert_eq!(c.call(SessionList {}).await.unwrap().sessions[0].clients, 0);
}

#[test]
fn build_001_pinned_zig_build() {
    let pin = read("zig-version");
    let zon = read("crates/femux-vt/zig/build.zig.zon");
    assert!(zon.contains(&format!(".minimum_zig_version = \"{}\"", pin.trim())));
    assert!(
        zon.contains("ghostty/archive/") && zon.contains(".hash = "),
        "ghostty is pinned by commit and hash"
    );
    assert!(read("mise.toml").contains(&format!("zig = \"{}\"", pin.trim())));
    assert!(
        read("crates/femux-vt/build.rs").contains("ghostty-vt-static"),
        "libghostty-vt is linked statically"
    );
}

#[test]
fn build_002_rust_is_pinned() {
    let channel = read("rust-toolchain.toml")
        .lines()
        .find_map(|l| {
            l.strip_prefix("channel = ")
                .map(|v| v.trim_matches('"').to_owned())
        })
        .unwrap();
    assert!(
        channel.split('.').count() == 3 && channel.chars().all(|c| c.is_ascii_digit() || c == '.'),
        "{channel}"
    );
    let mise = read("mise.toml");
    assert!(
        mise.contains(&format!("rust = {{ version = \"{channel}\"")),
        "mise.toml pins rust {channel}"
    );
    assert!(mise.contains("clippy"), "mise installs clippy (CI runs it)");
}

/// CI runs the `ci` task from mise.toml, which must hold clippy and the tests: on Linux by itself,
/// on macOS when started by hand.
#[test]
fn build_003_ci_runs_lint_and_tests() {
    let ci = read(".github/workflows/ci.yml");
    for needle in [
        "ubuntu-latest",
        "macos-latest",
        "workflow_dispatch",
        "run: mise run ci",
    ] {
        assert!(ci.contains(needle), "ci.yml lacks {needle}");
    }
    let mise = read("mise.toml");
    let task = mise
        .split("[tasks.ci]")
        .nth(1)
        .and_then(|t| t.split("\n[").next())
        .expect("mise.toml has a [tasks.ci]");
    for needle in [
        "cargo clippy --workspace --all-targets -- -D warnings",
        "cargo test --workspace",
    ] {
        assert!(task.contains(needle), "the ci task lacks {needle}");
    }
}

/// Requirement IDs and the lines that define them, in the feature specs.
fn requirements() -> Vec<(String, String)> {
    feature_specs()
        .lines()
        .filter_map(|l| {
            // `- REQ-AGT-001 (tier 1, authoritative): …`: the id ends at a colon or a blank.
            let id = l.strip_prefix("- REQ-")?.split([':', ' ']).next()?;
            Some((format!("REQ-{id}"), l.to_owned()))
        })
        .collect()
}

/// The code spans of `text`.
fn code_spans(text: &str) -> impl Iterator<Item = &str> {
    text.split('`').skip(1).step_by(2)
}

/// REQ-TEST-002: every requirement has a passing test in conformance.md, unless it is deferred,
/// and every test listed there exists.
#[test]
fn test_002_every_requirement_is_mapped_to_tests_that_exist() {
    let conf = read("spec/conformance.md");
    let rows: Vec<Vec<&str>> = conf
        .lines()
        .filter(|l| l.starts_with("| "))
        .map(|l| l.split('|').map(str::trim).collect())
        .collect();
    let all = requirements();
    assert!(all.len() > 100, "{}", all.len());
    let unmapped: Vec<&String> = all
        .iter()
        .filter(|(_, line)| !line.contains("(Deferred"))
        .map(|(id, _)| id)
        .filter(|id| {
            !rows
                .iter()
                .any(|r| r[1].contains(id.as_str()) && r[2].contains('`') && r[3] == "pass")
        })
        .collect();
    assert!(unmapped.is_empty(), "without a passing test: {unmapped:?}");

    let code: String = rust_files(&root().join("crates"))
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .filter(|p| !p.components().any(|c| c.as_os_str() == "zig"))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    let gone: Vec<&str> = rows
        .iter()
        .flat_map(|r| code_spans(r[2]))
        .filter_map(|t| t.rsplit_once("::"))
        .map(|(_, name)| name)
        .filter(|n| *n != "*" && !code.contains(&format!("fn {n}(")))
        .collect();
    assert!(gone.is_empty(), "listed but not in the code: {gone:?}");
}

/// Every markdown file under `dir`.
fn markdown(dir: &str) -> Vec<PathBuf> {
    rust_files(&root().join(dir))
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect()
}

/// The relative files `text` links to, without anchors.
fn links(text: &str) -> Vec<String> {
    text.split("](")
        .skip(1)
        .filter_map(|r| r.split([')', '#']).next())
        .filter(|l| !l.is_empty() && !l.contains("://") && !l.contains(char::is_whitespace))
        .map(str::to_owned)
        .collect()
}

#[test]
fn test_007_spec_links_resolve_and_every_feature_is_mapped() {
    for file in markdown("spec") {
        let text = std::fs::read_to_string(&file).unwrap();
        for l in links(&text) {
            let to = file.parent().unwrap().join(&l);
            assert!(to.exists(), "{}: broken link {l}", file.display());
        }
    }
    let map = links(&read("spec/SPEC.md"));
    for area in std::fs::read_dir(root().join("spec")).unwrap() {
        let area = area.unwrap().path();
        let name = area.file_name().unwrap().to_str().unwrap().to_owned();
        if !area.is_dir() || name == "adr" || name == "design" {
            continue;
        }
        for file in markdown(&format!("spec/{name}")) {
            let file = format!("{name}/{}", file.file_name().unwrap().to_str().unwrap());
            assert!(map.contains(&file), "SPEC.md does not map {file}");
        }
    }
}

#[test]
fn test_007_requirement_ids_are_defined_once() {
    let mut seen = std::collections::BTreeSet::new();
    for (id, _) in requirements() {
        assert!(seen.insert(id.clone()), "{id} is defined twice");
    }
}

/// `YYYYMMDD-<short-name>.md`, dated as its front matter says, and in the index.
#[test]
fn test_007_decision_records_are_named_and_listed() {
    let index = links(&read("spec/adr/README.md"));
    for file in markdown("spec/adr") {
        let name = file.file_name().unwrap().to_str().unwrap();
        if name == "README.md" {
            continue;
        }
        let (date, slug) = name.split_once('-').unwrap_or((name, ""));
        assert!(
            date.len() == 8 && date.chars().all(|c| c.is_ascii_digit()),
            "{name} does not start with a date"
        );
        let words = slug.trim_end_matches(".md").split('-').count();
        assert!((2..=5).contains(&words), "{name}: use two to five words");
        let text = std::fs::read_to_string(&file).unwrap();
        let dated = format!("date: {}-{}-{}", &date[..4], &date[4..6], &date[6..]);
        assert!(text.lines().any(|l| l == dated), "{name} lacks `{dated}`");
        assert!(index.contains(&name.to_owned()), "README.md lacks {name}");
    }
}

/// ARCHITECTURE.md's crate table: every crate, and the femux crates each one uses.
#[test]
fn test_007_architecture_lists_every_crate() {
    let uses = |manifest: &str| -> Vec<String> {
        deps(manifest)
            .into_iter()
            .filter(|d| d.starts_with("femux-") && !d.starts_with("femux-plugin-"))
            .collect()
    };
    let mut want = std::collections::BTreeMap::new();
    for e in std::fs::read_dir(root().join("crates")).unwrap() {
        let name = e.unwrap().file_name().to_string_lossy().into_owned();
        if name.starts_with("femux-") {
            want.insert(name.clone(), uses(&format!("crates/{name}/Cargo.toml")));
        }
    }
    let plugins = plugin_dirs()
        .iter()
        .flat_map(|p| uses(&format!("crates/plugins/{p}/Cargo.toml")))
        .collect();
    want.insert("plugins/*".to_owned(), plugins);
    for used in want.values_mut() {
        used.sort();
        used.dedup();
    }

    let text = read("spec/ARCHITECTURE.md");
    let (_, table) = text.split_once("\n| Crate |").expect("the crate table");
    let listed: std::collections::BTreeMap<String, Vec<String>> = table
        .lines()
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .map(|l| {
            let cells: Vec<&str> = l.split('|').map(str::trim).collect();
            let used = code_spans(cells[3]).map(str::to_owned).collect();
            (cells[1].trim_matches('`').to_owned(), used)
        })
        .collect();
    assert_eq!(listed, want, "ARCHITECTURE.md (left), manifests (right)");
}
