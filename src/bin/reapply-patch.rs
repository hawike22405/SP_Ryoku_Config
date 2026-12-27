use anyhow::{Result, ensure};
use std::fs;
const OLD: &str = r###"            const names = [String(spec.label ?? "")]
            const group = String(spec.group ?? spec.label ?? "")
            const row = root.derive(spec, { kind: "action", button: "Open", ryokuPage: owner.page, path: undefined, fallback: undefined,
                bundle: undefined, visibleWhen: undefined, showIf: undefined, locked: undefined, note: undefined, warns: undefined, tune: false, names: names,
                keywords: Array.from(spec.keywords ?? []).concat([String(spec.label ?? "")]),
                get label() { return names.length > 1 ? group : names[0] },
                get description() { return Translation.tr("Ryoku sets this in Settings › %1: %2.").arg(Translation.tr(owner.title)).arg(names.map(name => Translation.tr(name)).join(", ")) },
                run: () => root.openRyoku(owner.page) })"###;
const NEW: &str = r###"            const names = [String(spec.label ?? "")]
            const group = String(spec.group ?? spec.label ?? "")
            const label = names.length > 1 ? group : names[0]
            const description = Translation.tr("Ryoku sets this in Settings › %1: %2.").arg(Translation.tr(owner.title)).arg(names.map(name => Translation.tr(name)).join(", "))
            const row = root.derive(spec, { kind: "action", button: "Open", ryokuPage: owner.page, path: undefined, fallback: undefined,
                bundle: undefined, visibleWhen: undefined, showIf: undefined, locked: undefined, note: undefined, warns: undefined, tune: false, names: names,
                keywords: Array.from(spec.keywords ?? []).concat([String(spec.label ?? "")]),
                label: label,
                description: description,
                run: () => root.openRyoku(owner.page) })"###;
fn main() -> Result<()> {
    let store = ryoku_tools::home()?.join(".local/state/ryoku/store");
    let path = store
        .join("qml/inir/modules/iris/settings/IrisOptions.qml")
        .canonicalize()?;
    ensure!(path.starts_with(store.join("unpacked/subshells/iris").canonicalize()?));
    let text = fs::read_to_string(&path)?;
    if text.contains("const label = names.length > 1 ? group : names[0]") {
        return Ok(());
    }
    ensure!(text.matches(OLD).count() == 1, "Unknown Iris revision");
    let tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    fs::write(tmp.path(), text.replacen(OLD, NEW, 1))?;
    fs::set_permissions(tmp.path(), path.metadata()?.permissions())?;
    ensure!(fs::read_to_string(&path)? == text);
    tmp.persist(path)?;
    Ok(())
}
