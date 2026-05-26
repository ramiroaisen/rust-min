asm_dir := "target/asm"
llvm_dir := "target/llvm"

# Emit release assembly for each binary via rustc (--emit asm).
asm:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p {{asm_dir}}
    for bin in hello-world echo ok error; do
      cargo rustc --release --bin "$bin" -- --emit "asm={{asm_dir}}/${bin}.s"
    done

# Emit release LLVM IR for each binary via rustc (--emit llvm-ir).
llvm:
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p {{llvm_dir}}
    for bin in hello-world echo ok error; do
      cargo rustc --release --bin "$bin" -- --emit "llvm-ir={{llvm_dir}}/${bin}.ll"
    done
