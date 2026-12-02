# Typr 0.2.0-rc.1

Status: source release candidate, automated CI verified on 5c7adab2993192f344bfcbaf80706874bf8481bd ([run 46937153921](https://github.com/sguzman/typr/actions/runs/46937153921)); local interactive QA pending. Not a stable release.

## Changes from the original prototype

- Nat-first checked numeric semantics, explicit false/unknown/resource-limit distinction.
- Validated primitive assumptions, typed identities, live composition, structural property inference.
- Parity refinements with complement/conjunction and explanatory dependency inventory.
- Collection normalization and five equality modes, with equality reason categories.
- Products, sums, explicit reusable signature templates and higher-order interfaces.
- Batch file/stdin execution, fail-fast line diagnostics, executable examples, CLI help/version.
- Locked Nix/Cargo environment and automated tests.

## Reproduce

Check out the exact candidate commit identified in the project checkpoint or accompanying QA instructions. From that checkout:

```sh
nix flake check
nix build
./result/bin/typr --version
./result/bin/typr --script examples/signature-first.typr
./result/bin/typr --script examples/higher-order.typr
```

Alternative: `cargo test --locked` and `cargo build --locked --release` with an edition-2024 Rust toolchain. Nix pins the package set; Cargo.lock pins dependencies. This is reproducible build configuration, not a verified bit-for-bit reproducibility claim. CI tests Linux x86_64; aarch64-linux is declared but not independently verified.

## Local acceptance checklist

1. Build with Nix and confirm `typr 0.2.0-rc.1`.
2. Execute all four examples; compare key observations in examples/README.md. Expect successful exit.
3. Start `./result/bin/typr`. Run :help, :fn f Nat Nat, :query (any odd (map f (range 1 3))), :refine f even, repeat the query. Expect unknown, then false.
4. Test arrow-key history and line editing; run a deliberately invalid command, confirm an error and continued prompt; quit with :q. Restart and confirm previous command history is available.
5. Run `printf '%s\\n' ':fn f Nat Nat' ':bad' | ./result/bin/typr --script -`. Expect a line-2 diagnostic and nonzero exit.

Report build/version, script replay, REPL interaction/history and any unexpected output. Do not delete existing history or install globally for QA.

## Known limits

Conditional reasoning is not a certified proof; assumptions are conservatively checked, not completely solved. Numeric evaluation uses bounded checked integers. Generic values, lambda/application and implicit polymorphism are not implemented. Named expansion is bounded; arbitrary nesting and total expression cost are not comprehensively bounded. Equality explanations identify rules, not formal proof certificates. No stable machine-readable output contract. Local interactive QA completed on follow-up fix.

Local QA update: original candidate built successfully and all four examples replayed correctly. Multiline paste defect corrected in 6086abe4d964357e4e3971e93065ca5e7ba9670d, verified by CI 46941971908 and local transcript. User screenshot confirmed persistent command recall after restart. M6 accepted. Use the fix commit for the latest verified candidate; no separate GitHub tag or release has been published.
