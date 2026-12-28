//! The subcommands with subcommands of their own: tab, pane, layout, keys, integration, config.

use super::*;

/// `femux tab …`.
pub fn tab(t: &TabCmd, socket: &Path) -> R {
    let mut c = connect(socket)?;
    match t {
        TabCmd::New {
            session,
            cwd,
            title,
            index,
            cmd,
        } => {
            let s = session_of(&mut c, session)?;
            let r = c
                .call(m::TabCreate {
                    session: s,
                    cwd: cwd.clone(),
                    cmd: joined(cmd),
                    title: title.clone(),
                    index: *index,
                    restore: None,
                })
                .or_else(err)?;
            ok(
                r.tab_id.clone(),
                json!({"tab_id": r.tab_id, "pane_id": r.pane_id}),
            )
        }
        TabCmd::Close { tab } => {
            let id = tab_of(&mut c, tab, &None)?;
            c.call(m::TabClose { tab_id: id.clone() }).or_else(err)?;
            ok("", json!({"tab_id": id}))
        }
        TabCmd::Rename { title, tab } => {
            let id = tab_of(&mut c, tab, &None)?;
            c.call(m::TabRename {
                tab_id: id.clone(),
                title: title.clone(),
            })
            .or_else(err)?;
            ok("", json!({"tab_id": id, "title": title}))
        }
        TabCmd::Select { tab, session } => {
            let id = tab_of(&mut c, &Some(tab.clone()), session)?;
            c.call(m::TabSelect {
                view_id: None,
                tab_id: id.clone(),
            })
            .or_else(err)?;
            ok("", json!({"tab_id": id}))
        }
    }
}

/// `femux pane …`.
pub fn pane(p: &PaneCmd, socket: &Path) -> R {
    let mut c = connect(socket)?;
    match p {
        PaneCmd::Split {
            sel,
            dir,
            cwd,
            preselect,
            cmd,
        } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            let dir = match dir.as_str() {
                "h" => m::SplitDir::H,
                "v" => m::SplitDir::V,
                d => return Err(format!("dir {d:?} is not h or v")),
            };
            let preselect = preselect.as_deref().map(direction).transpose()?;
            let r = c
                .call(m::LayoutSplit {
                    pane_id: pane,
                    dir,
                    ratio: None,
                    cwd: cwd.clone(),
                    cmd: joined(cmd),
                    preselect,
                })
                .or_else(err)?;
            ok(r.pane_id.clone(), json!({"pane_id": r.pane_id}))
        }
        PaneCmd::Close { sel } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            c.call(m::LayoutClose {
                pane_id: pane.clone(),
            })
            .or_else(err)?;
            ok("", json!({"pane_id": pane}))
        }
        PaneCmd::Focus { target, sel } => {
            let (pane_id, dir) = if is_ulid(target) || target.contains(':') {
                (pane_of(&mut c, &Some(target.clone()))?, None)
            } else {
                (pane_of(&mut c, &sel.pane)?, Some(direction(target)?))
            };
            let r = c
                .call(m::LayoutFocus {
                    view_id: None,
                    pane_id: Some(pane_id),
                    dir,
                })
                .or_else(err)?;
            ok(r.pane_id.clone(), json!({"pane_id": r.pane_id}))
        }
        PaneCmd::Resize { dir, delta, sel } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            c.call(m::LayoutResize {
                pane_id: pane.clone(),
                dir: direction(dir)?,
                delta_cells: *delta,
            })
            .or_else(err)?;
            ok("", json!({"pane_id": pane}))
        }
        PaneCmd::Info { sel } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            let i = c.call(m::PaneInfo { pane_id: pane }).or_else(err)?;
            let mut text = format!(
                "id: {}\ntab: {}\nsession: {}\npid: {}\ncwd: {}\nfg: {} ({})\ntitle: {}",
                i.id, i.tab, i.session, i.pid, i.cwd, i.fg_cmd, i.fg_pid, i.title
            );
            if let Some(cmd) = &i.cmd {
                text.push_str(&format!("\ncmd: {cmd}"));
            }
            for (k, v) in &i.meta {
                text.push_str(&format!("\n{k}={v}"));
            }
            ok(text, info_json(&i))
        }
        PaneCmd::Set { kv, unset, sel } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            let mut set = std::collections::BTreeMap::new();
            for pair in kv {
                let (k, v) = pair
                    .split_once('=')
                    .ok_or_else(|| format!("{pair:?} is not key=value"))?;
                set.insert(k.to_owned(), v.to_owned());
            }
            c.call(m::PaneSetMeta {
                pane_id: pane.clone(),
                set: Some(set.clone()),
                unset: Some(unset.clone()),
            })
            .or_else(err)?;
            ok("", json!({"pane_id": pane, "set": set, "unset": unset}))
        }
        PaneCmd::Cat { lines, sel } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            let n = (*lines).max(1);
            let r = c
                .call(m::ScrollbackRead {
                    pane_id: pane,
                    from_line: -(n as i64),
                    count: n + 500,
                })
                .or_else(err)?;
            let mut out: Vec<String> = r
                .lines
                .iter()
                .map(|l| {
                    l.iter()
                        .map(|c| if c.ch.is_empty() { " " } else { c.ch.as_str() })
                        .collect::<String>()
                        .trim_end()
                        .to_owned()
                })
                .collect();
            while out.last().is_some_and(String::is_empty) {
                out.pop();
            }
            let keep = out.len().saturating_sub(n as usize);
            let out = out.split_off(keep);
            ok(out.join("\n"), json!({"lines": out}))
        }
        PaneCmd::Send {
            text,
            key,
            no_enter,
            sel,
        } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            pane_io::send(&mut c, &pane, &text.join(" "), key, *no_enter)
        }
        PaneCmd::Wait {
            until,
            quiet,
            exit: _,
            timeout,
            sel,
        } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            let what = match (until, quiet) {
                (Some(re), _) => pane_io::Until::Text(re),
                (_, Some(d)) => pane_io::Until::Quiet(*d),
                _ => pane_io::Until::Exit,
            };
            pane_io::wait(&mut c, &pane, what, *timeout)
        }
        PaneCmd::Signal { sig, sel } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            let sig = match sig.to_ascii_uppercase().as_str() {
                "SIGINT" | "INT" => m::Signal::Sigint,
                "SIGTERM" | "TERM" => m::Signal::Sigterm,
                "SIGKILL" | "KILL" => m::Signal::Sigkill,
                "SIGHUP" | "HUP" => m::Signal::Sighup,
                "SIGWINCH" | "WINCH" => m::Signal::Sigwinch,
                s => return Err(format!("unknown signal {s:?}")),
            };
            c.call(m::PaneSignal {
                pane_id: pane.clone(),
                sig,
            })
            .or_else(err)?;
            ok("", json!({"pane_id": pane}))
        }
        PaneCmd::Respawn { sel, cmd } => {
            let pane = pane_of(&mut c, &sel.pane)?;
            c.call(m::PaneRespawn {
                pane_id: pane.clone(),
                cmd: joined(cmd),
            })
            .or_else(err)?;
            ok("", json!({"pane_id": pane}))
        }
    }
}

/// `femux layout …`.
pub fn layout(l: &LayoutCmd, socket: &Path) -> R {
    match l {
        LayoutCmd::Save { name, tab } => {
            let mut c = connect(socket)?;
            let id = tab_of(&mut c, tab, &None)?;
            let p = layouts::save(&mut c, name, &id)?;
            ok(p.display().to_string(), json!({"name": name, "path": p}))
        }
        LayoutCmd::Load { name, session } => {
            let mut c = connect(socket)?;
            let s = session_of(&mut c, session)?;
            let template = layouts::read(name)?;
            let tab = layouts::load(&mut c, &s, &template)?;
            ok(tab.clone(), json!({"name": name, "tab_id": tab}))
        }
        LayoutCmd::List => {
            let names = layouts::list();
            ok(names.join("\n"), json!({"layouts": names}))
        }
        LayoutCmd::Export { name, tab } => {
            let v = match name {
                Some(n) => layouts::read(n)?,
                None => {
                    let mut c = connect(socket)?;
                    let id = tab_of(&mut c, tab, &None)?;
                    layouts::snapshot(&mut c, &id)?
                }
            };
            ok(serde_json::to_string_pretty(&v).unwrap(), v)
        }
    }
}

/// `femux keys …`.
pub fn keys(k: &KeysCmd, cfg: &Config, all_plugins: Vec<Plugin>) -> R {
    let mut b = femux_client::bindings::Bindings::from_config(&config::client(cfg));
    for p in all_plugins.iter().filter_map(|p| p.client.as_ref()) {
        b.add_plugin(&p.bindings());
    }
    match k {
        KeysCmd::List => {
            let list = b.list();
            let text = list
                .iter()
                .map(|(t, k, a, d)| format!("{t:<7}{k:<14}{a:<24}{d}"))
                .collect::<Vec<_>>()
                .join("\n");
            let json = list
                .iter()
                .map(|(t, k, a, d)| json!({"table": t, "key": k, "action": a, "description": d}))
                .collect::<Vec<_>>();
            ok(text, json!({"bindings": json}))
        }
        KeysCmd::Explain { key } => {
            let found = b.explain(key);
            if found.is_empty() {
                return Err(format!("{key} is not bound"));
            }
            let text = found
                .iter()
                .map(|(t, a, d)| format!("{t}: {a} ({d})"))
                .collect::<Vec<_>>()
                .join("\n");
            let json = found
                .iter()
                .map(|(t, a, d)| json!({"table": t, "action": a, "description": d}))
                .collect::<Vec<_>>();
            ok(text, json!({"key": key, "bindings": json}))
        }
    }
}

/// `femux integration …`.
pub fn integration(i: &IntegrationCmd, socket: &Path) -> R {
    match i {
        IntegrationCmd::Install { agent } => {
            let p = integration::install(agent)?;
            let next = match agent.as_str() {
                "codex" => "\nrun /hooks in Codex to review and trust them",
                _ => "\nagents already running pick them up when restarted",
            };
            ok(
                format!("wrote {}{next}", p.display()),
                json!({"agent": agent, "path": p}),
            )
        }
        IntegrationCmd::Uninstall { agent } => {
            let p = integration::uninstall(agent)?;
            ok(
                format!("cleaned {}", p.display()),
                json!({"agent": agent, "path": p}),
            )
        }
        IntegrationCmd::Status => {
            let mut rows = Vec::new();
            for a in integration::AGENTS {
                rows.push((
                    *a,
                    integration::status(a)?,
                    integration::hook_files(a)?.remove(0),
                ));
            }
            let text = rows
                .iter()
                .map(|(a, st, _)| match *st {
                    "outdated" => format!("{a:<12} outdated: femux integration install {a}"),
                    _ => format!("{a:<12} {st}"),
                })
                .collect::<Vec<_>>()
                .join("\n");
            let json = rows
                .iter()
                .map(|(a, st, p)| json!({"agent": a, "status": st, "path": p}))
                .collect::<Vec<_>>();
            ok(text, json!({"integrations": json}))
        }
        IntegrationCmd::Hook { agent, event } => {
            // Only a hook without an argument (Claude Code) delivers its event on stdin;
            // Codex passes JSON as the argument with stdin left open.
            let mut stdin = String::new();
            if event.is_none() {
                let _ = io::Read::read_to_string(&mut io::stdin(), &mut stdin);
            }
            let told = integration::told(agent, event.as_deref(), &stdin);
            // Outside femux, or with its server gone, the hook must not disturb the agent.
            if told.state.is_none() && told.session.is_none()
                || std::env::var_os("FEMUX_PANE").is_none()
                || !running(socket)
            {
                return ok("", json!({"ignored": true}));
            }
            let mut c = connect(socket)?;
            let pane = pane_of(&mut c, &None)?;
            let since = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let mut set = std::collections::BTreeMap::new();
            if let Some(state) = told.state {
                set.insert("agent.state".to_owned(), state.to_owned());
                set.insert("agent.source".to_owned(), "hook".to_owned());
                set.insert("agent.since".to_owned(), since.to_string());
            }
            set.insert("agent.name".to_owned(), agent.clone());
            if let Some(id) = &told.session {
                set.insert("agent.session".to_owned(), format!("{agent}:{id}"));
            }
            c.call(m::PaneSetMeta {
                pane_id: pane.clone(),
                set: Some(set),
                unset: None,
            })
            .or_else(err)?;
            ok("", json!({"pane_id": pane, "state": told.state}))
        }
    }
}

/// `femux config …`.
pub fn config(c: &ConfigCmd) -> R {
    match c {
        ConfigCmd::Check => config_check(),
        ConfigCmd::Edit => {
            let path = femux_config::config_path();
            if !path.exists() {
                if let Some(d) = path.parent() {
                    std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
                }
                std::fs::write(&path, EXAMPLE_CONFIG)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
            }
            let editor = std::env::var("VISUAL")
                .or_else(|_| std::env::var("EDITOR"))
                .unwrap_or_else(|_| "vi".into());
            let status = Proc::new("sh")
                .arg("-c")
                .arg(format!("{editor} \"$1\""))
                .arg("sh")
                .arg(&path)
                .status()
                .map_err(|e| format!("{editor}: {e}"))?;
            if !status.success() {
                return Err(format!("{editor} exited with {status}"));
            }
            Config::load(&path)?;
            ok(
                format!("{} is valid", path.display()),
                json!({"path": path, "ok": true}),
            )
        }
    }
}
