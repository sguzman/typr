use std::io;
use std::path::PathBuf;

use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;
use tracing::{debug, info};

use crate::algebra::Definition;
use crate::ast::{EqMode, Query, Sexp};
use crate::env::{Env, FuncSpec, seed_builtins};
use crate::facts::{EvalResult, effective_props, eval_expr, infer_props_from_body, path_props};
use crate::parser::{
    parse_expr, parse_expr_str, parse_op_str, parse_pred, parse_query_str, parse_sexp,
    parse_two_sexps, parse_ty_from_sexp,
};
use crate::query::{answer_query, equivalent, explain_equivalence, explain_query, normalize_typed};
use crate::template::Template;
use crate::typecheck::{type_of_expr, validate_spec};

fn print_help() {
    println!("Commands:");
    println!("  :help");
    println!("  :quit | :q");
    println!("  :trace on|off");
    println!("  :show");
    println!("  :fn <name> <InTy> <OutTy>            -- signature-only function declaration");
    println!("  :template <name> ($A ...) <input> <output>");
    println!("  :instantiate <name> <template> <type> ...");
    println!("  :compose <name> <first> <second>    -- ordered named composition");
    println!("  :identity <name> <type>             -- typed identity");
    println!("  :signature <name>                   -- resolve a function signature");
    println!("  :body <name> <op-sexp>               -- attach reified function body");
    println!(
        "  :prop <name> <prop>                  -- prop: produces_even|produces_odd|monotone|injective"
    );
    println!("  :refine <name> <pred>               -- universal output refinement");
    println!("  :type <expr-sexp>");
    println!("  :query <query-sexp>");
    println!("  :explain <query-sexp>               -- answer and reasoning provenance");
    println!(
        "  :eq <mode> <expr1> <expr2>           -- mode: syntactic|semantic|permutation|set|canonical"
    );
    println!("  :explain-eq <mode> <expr1> <expr2>  -- equality answer and reason");
    println!("  :normalize <expr-sexp>             -- typed sequence normal form");
    println!("Types: Nat, Bool, (List A), (-> A B), (Prod A B), (Sum A B)");
    println!("  :eval <expr-sexp>");
    println!();
    println!("Expression forms:");
    println!("  (range a b)");
    println!("  (map f expr)");
    println!("  (sort expr)");
    println!("  (unique expr)");
    println!("  (canon expr)");
    println!();
    println!("Operator forms for :body:");
    println!("  (id)");
    println!("  (add k)");
    println!("  (mul k)");
    println!("  (pow p)");
    println!("  (comp op1 op2)");
    println!("  (seq op1 op2 op3 ...)");
    println!();
    println!("Query forms:");
    println!("  (any odd expr)");
    println!("  (all even expr)");
    println!("  (is sorted expr)");
    println!("  (is unique expr)");
    println!("  (is canonical expr)");
}

fn show_env(env: &Env) {
    println!("trace = {}", env.trace);
    println!("Templates:");
    let mut templates: Vec<_> = env.templates.iter().collect();
    templates.sort_by_key(|(name, _)| *name);
    for (name, template) in templates {
        println!("  {name} {template}");
    }
    println!("Functions:");
    if env.funcs.is_empty() && env.definitions.is_empty() {
        println!("  (none)");
        return;
    }

    let mut names: Vec<_> = env.funcs.keys().collect();
    names.sort();

    for name in names {
        let spec = &env.funcs[name];
        let inferred = spec
            .body
            .as_ref()
            .map(infer_props_from_body)
            .unwrap_or_default();
        let effective = effective_props(spec);

        let explicit_props = if spec.props.is_empty() {
            "[]".to_string()
        } else {
            let props = spec
                .props
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{props}]")
        };

        let inferred_props = if inferred.is_empty() {
            "[]".to_string()
        } else {
            let props = inferred
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{props}]")
        };

        let effective_props = if effective.is_empty() {
            "[]".to_string()
        } else {
            let props = effective
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            format!("[{props}]")
        };

        let body = spec
            .body
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| "<none>".to_string());

        println!(
            "  {name} : {} -> {}  explicit={} inferred={} effective={} body={}",
            spec.input, spec.output, explicit_props, inferred_props, effective_props, body
        );
    }
    let mut derived: Vec<_> = env.definitions.keys().collect();
    derived.sort();
    for name in derived {
        match env
            .resolve(name)
            .and_then(|path| Ok((path, path_props(env, name)?)))
        {
            Ok((path, props)) => {
                let sig = path.signature();
                println!(
                    "  {name} : {} -> {} derived={props:?} path={:?}",
                    sig.input,
                    sig.output,
                    path.steps()
                );
            }
            Err(err) => println!("  {name}: invalid definition: {err}"),
        }
    }
}

fn parse_fn_signature(rest: &str) -> Result<(String, crate::ast::Ty, crate::ast::Ty), String> {
    let parsed = parse_sexp(&format!("({rest})"))?;
    let Sexp::List(parts) = parsed else {
        return Err("usage: :fn <name> <InTy> <OutTy>".to_string());
    };
    let [Sexp::Atom(name), input, output] = parts.as_slice() else {
        return Err("usage: :fn <name> <InTy> <OutTy>".to_string());
    };
    Ok((
        name.clone(),
        parse_ty_from_sexp(input)?,
        parse_ty_from_sexp(output)?,
    ))
}

fn parse_eq_args(rest: &str) -> Result<(EqMode, crate::ast::Expr, crate::ast::Expr), String> {
    let mut split = rest.trim().splitn(2, char::is_whitespace);
    let mode_atom = split
        .next()
        .ok_or_else(|| "usage: :eq <mode> <expr1> <expr2>".to_string())?;
    let exprs = split
        .next()
        .ok_or_else(|| "usage: :eq <mode> <expr1> <expr2>".to_string())?;

    let mode = EqMode::from_atom(mode_atom).ok_or_else(|| {
        format!(
            "unknown equivalence mode '{mode_atom}' (expected syntactic|semantic|permutation|set|canonical)"
        )
    })?;

    let (lhs_sexp, rhs_sexp) = parse_two_sexps(exprs.trim())?;
    let lhs = parse_expr(&lhs_sexp)?;
    let rhs = parse_expr(&rhs_sexp)?;

    Ok((mode, lhs, rhs))
}

fn print_query_answer(query: &Query, answer: Option<bool>) {
    match answer {
        Some(value) => println!("{} => {}", query, value),
        None => println!("{} => unknown", query),
    }
}

fn strip_hash_comment(line: &str) -> &str {
    match line.find('#') {
        Some(idx) => &line[..idx],
        None => line,
    }
}

pub fn handle_command(env: &mut Env, line: &str) -> Result<bool, String> {
    let trimmed = strip_hash_comment(line).trim();

    if trimmed.is_empty() {
        return Ok(true);
    }

    if env.trace {
        info!(command = trimmed, "handling command");
    }

    if trimmed == ":help" {
        print_help();
        return Ok(true);
    }

    if trimmed == ":quit" || trimmed == ":q" {
        return Ok(false);
    }

    if trimmed == ":show" {
        show_env(env);
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":trace ") {
        match rest.trim() {
            "on" => env.trace = true,
            "off" => env.trace = false,
            other => {
                return Err(format!(
                    "expected ':trace on' or ':trace off', got '{other}'"
                ));
            }
        }
        println!("trace = {}", env.trace);
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":template ") {
        let Sexp::List(parts) = parse_sexp(&format!("({rest})"))? else {
            return Err("invalid template declaration".to_string());
        };
        let [Sexp::Atom(name), Sexp::List(params), input, output] = parts.as_slice() else {
            return Err("usage: :template <name> ($A ...) <input> <output>".to_string());
        };
        let parameters = params
            .iter()
            .map(|param| match param {
                Sexp::Atom(name) => Ok(name.clone()),
                _ => Err("template parameters must be atoms".to_string()),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let template = Template::new(parameters, input.clone(), output.clone())?;
        env.register_template(name.clone(), template)?;
        println!("declared signature template '{name}'");
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":instantiate ") {
        let Sexp::List(parts) = parse_sexp(&format!("({rest})"))? else {
            return Err("invalid template instantiation".to_string());
        };
        let [Sexp::Atom(name), Sexp::Atom(template), args @ ..] = parts.as_slice() else {
            return Err("usage: :instantiate <name> <template> <type> ...".to_string());
        };
        let args = args
            .iter()
            .map(parse_ty_from_sexp)
            .collect::<Result<Vec<_>, _>>()?;
        env.instantiate_template(name.clone(), template, &args)?;
        println!("instantiated signature '{name}' from '{template}'");
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":fn ") {
        let (name, input, output) = parse_fn_signature(rest)?;
        env.declare(name.clone(), FuncSpec::new(input, output))?;
        println!("declared function interface '{name}'");
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":compose ") {
        let parts: Vec<_> = rest.split_whitespace().collect();
        let [name, first, second] = parts.as_slice() else {
            return Err("usage: :compose <name> <first> <second>".to_string());
        };
        env.define(
            (*name).to_string(),
            Definition::Compose((*first).to_string(), (*second).to_string()),
        )?;
        println!("defined composition '{name}'");
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":identity ") {
        let parsed = parse_sexp(&format!("({rest})"))?;
        let Sexp::List(parts) = parsed else {
            return Err("usage: :identity <name> <type>".to_string());
        };
        let [Sexp::Atom(name), ty] = parts.as_slice() else {
            return Err("usage: :identity <name> <type>".to_string());
        };
        env.define(name.clone(), Definition::Identity(parse_ty_from_sexp(ty)?))?;
        println!("defined identity '{name}'");
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":signature ") {
        let name = rest.trim();
        let path = env.resolve(name)?;
        let sig = path.signature();
        println!("{name} : {} -> {}", sig.input, sig.output);
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":body ") {
        let mut split = rest.trim().splitn(2, char::is_whitespace);
        let name = split
            .next()
            .ok_or_else(|| "usage: :body <name> <op-sexp>".to_string())?;
        let body_src = split
            .next()
            .ok_or_else(|| "usage: :body <name> <op-sexp>".to_string())?;

        let body = parse_op_str(body_src)?;
        let inferred = infer_props_from_body(&body);

        let spec = env
            .funcs
            .get_mut(name)
            .ok_or_else(|| format!("unknown function '{name}'"))?;

        let mut candidate = spec.clone();
        candidate.body = Some(body.clone());
        validate_spec(&candidate)?;
        *spec = candidate;

        if env.trace {
            info!(function = name, body = %body, ?inferred, "attached function body");
        }

        println!("attached body for '{name}': {body}");
        if inferred.is_empty() {
            println!("inferred properties: []");
        } else {
            let rendered = inferred
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            println!("inferred properties: [{rendered}]");
        }
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":refine ") {
        let (name, pred) = parse_two_sexps(rest)?;
        let Sexp::Atom(name) = name else {
            return Err("usage: :refine <name> <pred>".to_string());
        };
        let pred = parse_pred(&pred)?;
        env.refine(&name, &pred)?;
        println!("refined '{name}' with {pred}");
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":prop ") {
        let parts: Vec<&str> = rest.split_whitespace().collect();
        if parts.len() != 2 {
            return Err(
                "usage: :prop <name> produces_even|produces_odd|monotone|injective".to_string(),
            );
        }
        let name = parts[0];
        let prop = crate::ast::FuncProp::from_atom(parts[1]).ok_or_else(|| {
            format!(
                "unknown property '{}' (expected produces_even|produces_odd|monotone|injective)",
                parts[1]
            )
        })?;

        let spec = env
            .funcs
            .get_mut(name)
            .ok_or_else(|| format!("unknown function '{name}'"))?;

        let mut candidate = spec.clone();
        candidate.props.insert(prop.clone());
        validate_spec(&candidate)?;
        *spec = candidate;
        println!("annotated '{name}' with {prop}");
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":type ") {
        let expr = parse_expr_str(rest)?;
        let ty = type_of_expr(env, &expr)?;
        println!("{} : {}", expr, ty);
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":explain ") {
        let query = parse_query_str(rest)?;
        let explanation = explain_query(env, &query)?;
        print_query_answer(&query, explanation.answer);
        println!("reason: {:?}", explanation.reason);
        println!("dependency inventory (not a minimal proof):");
        for dep in explanation.dependencies {
            println!(
                "  {}: explicit={:?}, body={}",
                dep.name, dep.explicit_properties, dep.has_body
            );
        }
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":query ") {
        let query = parse_query_str(rest)?;
        let answer = answer_query(env, &query)?;
        print_query_answer(&query, answer);
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":explain-eq ") {
        let (mode, lhs, rhs) = parse_eq_args(rest)?;
        let explanation = explain_equivalence(env, mode, &lhs, &rhs)?;
        match explanation.answer {
            Some(value) => println!("eq[{mode}] {lhs} {rhs} => {value}"),
            None => println!("eq[{mode}] {lhs} {rhs} => unknown"),
        }
        println!("reason: {:?}", explanation.reason);
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":eq ") {
        let (mode, lhs, rhs) = parse_eq_args(rest)?;
        let answer = equivalent(env, mode, &lhs, &rhs)?;
        match answer {
            Some(value) => println!("eq[{mode}] {} {} => {}", lhs, rhs, value),
            None => println!("eq[{mode}] {} {} => unknown", lhs, rhs),
        }
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":normalize ") {
        let expr = parse_expr_str(rest)?;
        let normalized = normalize_typed(env, &expr)?;
        println!("{}", normalized);
        return Ok(true);
    }

    if let Some(rest) = trimmed.strip_prefix(":eval ") {
        let expr = parse_expr_str(rest)?;
        match eval_expr(env, &expr)? {
            EvalResult::Value(values) => println!("{:?}", values),
            EvalResult::Unknown => println!("unknown"),
            EvalResult::ResourceLimited(reason) => println!("resource limited: {reason}"),
        }
        return Ok(true);
    }

    if trimmed.starts_with('(') {
        // Convenience mode: treat raw S-expression as query first, then expression type check.
        if let Ok(query) = parse_query_str(trimmed) {
            let answer = answer_query(env, &query)?;
            print_query_answer(&query, answer);
            return Ok(true);
        }

        let sexp = parse_sexp(trimmed)?;
        let expr = parse_expr(&sexp)?;
        let ty = type_of_expr(env, &expr)?;
        println!("{} : {}", expr, ty);
        return Ok(true);
    }

    Err("unknown command (try :help)".to_string())
}

/// Execute one command per line in a fresh, seeded environment.
pub fn run_script(reader: impl io::BufRead, source: &str) -> Result<(), String> {
    let mut env = Env::default();
    seed_builtins(&mut env);
    for (index, line) in reader.lines().enumerate() {
        let number = index + 1;
        let line = line.map_err(|err| format!("{source}:{number}: {err}"))?;
        match handle_command(&mut env, &line) {
            Ok(true) => {}
            Ok(false) => break,
            Err(err) => return Err(format!("{source}:{number}: {err}")),
        }
    }
    Ok(())
}

/// Dispatch a submitted editor buffer as individual commands, including bracketed paste.
/// Interactive errors do not abort subsequent commands; quit stops the entire buffer.
fn dispatch_interactive_buffer(
    env: &mut Env,
    buffer: &str,
    mut record_history: impl FnMut(&str),
    mut report_error: impl FnMut(&str),
) -> bool {
    for line in buffer.lines() {
        if !line.trim().is_empty() {
            record_history(line);
        }
        match handle_command(env, line) {
            Ok(true) => {}
            Ok(false) => return false,
            Err(err) => report_error(&err),
        }
    }
    true
}

pub fn run_repl() -> Result<(), String> {
    let mut env = Env::default();
    seed_builtins(&mut env);

    println!("Typr REPL (signature-first type theory calculator)");
    println!("Try :help");
    println!();

    let mut editor =
        DefaultEditor::new().map_err(|err| format!("failed to init line editor: {err}"))?;
    let history_path = repl_history_path();

    if let Err(err) = editor.load_history(&history_path) {
        if let ReadlineError::Io(io_err) = &err {
            if io_err.kind() != io::ErrorKind::NotFound {
                debug!(path = %history_path.display(), error = %err, "failed to load history");
            }
        } else {
            debug!(path = %history_path.display(), error = %err, "failed to load history");
        }
    } else {
        debug!(path = %history_path.display(), "loaded repl history");
    }

    loop {
        match editor.readline("tt> ") {
            Ok(buffer) => {
                let keep_running = dispatch_interactive_buffer(
                    &mut env,
                    &buffer,
                    |command| {
                        if let Err(err) = editor.add_history_entry(command) {
                            debug!(error = %err, "failed to add history entry");
                        }
                    },
                    |err| {
                        debug!(error = %err, "command failed");
                        eprintln!("error: {err}");
                    },
                );
                if !keep_running {
                    break;
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }
            Err(ReadlineError::Eof) => {
                println!();
                break;
            }
            Err(err) => {
                return Err(format!("failed to read line: {err}"));
            }
        }
    }

    if let Err(err) = editor.save_history(&history_path) {
        debug!(path = %history_path.display(), error = %err, "failed to save history");
    }

    Ok(())
}

fn repl_history_path() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".typr_history");
    }
    PathBuf::from(".typr_history")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pasted_commands_execute_in_order_and_recover_from_errors() {
        let mut env = Env::default();
        let mut history = Vec::new();
        let mut errors = Vec::new();
        let keep_running = dispatch_interactive_buffer(
            &mut env,
            "# pasted session\r\n\r\n:fn f Nat Nat\r\n:bad\r\n:refine f even\r\n:body f (mul 2)\r\n:q\r\n:fn skipped Nat Nat",
            |line| history.push(line.to_string()),
            |error| errors.push(error.to_string()),
        );
        assert!(!keep_running);
        assert_eq!(errors.len(), 1);
        assert_eq!(history.len(), 6);
        assert_eq!(history.last().unwrap(), ":q");
        assert!(!env.funcs.contains_key("skipped"));
        assert!(env.funcs["f"].body.is_some());
        assert!(
            env.funcs["f"]
                .props
                .contains(&crate::ast::FuncProp::ProducesEven)
        );
    }

    #[test]
    fn pasted_error_without_quit_keeps_repl_running() {
        let mut env = Env::default();
        let mut errors = Vec::new();
        assert!(dispatch_interactive_buffer(
            &mut env,
            ":bad\n:fn f Nat Nat",
            |_| {},
            |error| errors.push(error.to_string()),
        ));
        assert_eq!(errors.len(), 1);
        assert!(env.funcs.contains_key("f"));
    }

    #[test]
    fn strips_hash_comments() {
        assert_eq!(strip_hash_comment(":help # docs"), ":help ");
        assert_eq!(strip_hash_comment("# full line"), "");
        assert_eq!(strip_hash_comment(":q"), ":q");
    }
}
