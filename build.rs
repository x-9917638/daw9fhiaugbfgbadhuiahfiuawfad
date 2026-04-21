use lalrpop;
fn main() {
    lalrpop::Configuration::default()
        .always_use_colors()
        .emit_comments(false)
        .emit_report(false)
        .emit_rerun_directives(true)
        .emit_whitespace(false)
        .use_cargo_dir_conventions()
        .process()
        .unwrap();
}
