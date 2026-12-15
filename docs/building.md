# Building

Compile MUON’s `muon-kernel` crate or build its draft paper locally. The kernel needs the exact MONAD revision in the [kernel manifest](../kernel/Cargo.toml). The paper uses its own copies of MONAD’s and MUON’s definitions in `paper/shared/`.

## Check the kernel

Use Rust and Cargo. From the MUON repository root:

1. Check which revision of `monad-kernel` you have. The development commit in this guide is outside MONAD’s public history. Cargo can use a cached copy. For a fresh checkout, use the manifest and build instructions that came with the public MUON source.
2. Compile the kernel crate:

   ```bash
   cargo check --manifest-path kernel/Cargo.toml
   ```

   Cargo should finish the `dev` profile after checking `monad-kernel` and `muon-kernel`. The latter re-exports the former. The command checks that the two crates compile together.

## Build the paper

Install Make, Bash and a TeX distribution providing `pdflatex` and `bibtex`. Install `pdftotext` for the required text check and open the PDF to inspect the layout.

From MUON’s repository root, run:

```bash
make -C paper all validate
```

Open `paper/MUON.pdf` and check the text. The master imports MUON’s definitions and MONAD’s. If TeX reports a missing definitions file, check that `paper/shared/monad/definitions.tex` exists. This build uses only those two sets of shared definitions.

The [research statement](../paper/sections/00_problem_statement.tex) defines the proposed unit and its comparisons; it reports no working implementation or experiment. A PDF build checks typesetting, not the proposed unit’s behavior. Review missing-reference warnings and check that the rendered definitions and mathematical symbols are readable.

Return to the [unit interface](./index.md) to understand what a future implementation would need to provide.
