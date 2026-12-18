set export := true

BIN_NAME := "dcmki_viewer"

default:
    @just --list

[group('run')]
run file:
    cargo run -- {{file}}

[group('run')]
runr file:
    cargo run --profile rdebug -- {{file}}

[group('misc')]
build:
    cargo build --profile rdebug

# Execute as
# just heaptrack .; heaptrack_gui "$(ls -t heaptrack.* 2>/dev/null | head -n1)"
[group('profiling')]
heaptrack file:
    cargo build --profile rdebug
    RUST_LOG=debug heaptrack target/rdebug/dcmki_viewer {{file}}

# Execute as
# just hotspot .;hotspot perf.data
[group('profiling')]
hotspot file:
    cargo build --profile rdebug
    RUST_LOG=debug perf record -o perf.data --call-graph dwarf,8192 --aio -z --sample-cpu target/rdebug/dcmki_viewer {{file}}

# Execute as
# just samply .
[group('profiling')]
samply file:
    cargo build --profile rdebug
    samply record target/rdebug/dcmki_viewer {{file}}

[group('run')]
runv *args:
    cargo build --bin $BIN_NAME --profile rdebug
    valgrind --leak-check=full --show-leak-kinds=definite --track-origins=yes target/rdebug/$BIN_NAME {{args}}

[group('run')]
runs *args:
    export RUST_BACKTRACE=1
    export ASAN_SYMBOLIZER_PATH=$(which llvm-symbolizer)
    export ASAN_OPTIONS="symbolize=1:detect_leaks=0"
    ASAN_OPTIONS="symbolize=1:detect_leaks=0" RUSTFLAGS="-Zsanitizer=address" cargo +nightly run --target x86_64-unknown-linux-gnu --bin $BIN_NAME {{args}}

[group('setup')]
upgrade:
    cargo upgrade -i
    cargo update
    cd zelazo_gui && cargo upgrade -i && cargo update

[group('install')]
install:
    cargo install --path . --locked

[group('fix')]
fix:
    scripts/timed.sh fix cargo +nightly fmt
    scripts/timed.sh fix cargo clippy --fix --allow-dirty --allow-staged --all-targets --all-features
    scripts/timed.sh fix cargo +nightly fmt
    scripts/timed.sh fix cargo fmt

[group('fix')]
fixn:
    cargo +nightly fmt
    cargo +nightly clippy --fix --allow-dirty --allow-staged --all-features --all-targets
    cargo +nightly fmt
    cargo fmt

# Remove box-drawing / decorative Unicode chars from source files (e.g. ─ ━ │ ┃ ┌ ┐ └ ┘ etc.)
[group('misc')]
strip-box-chars:
    find src -name "*.rs" | xargs -I{} sed -i \
        's/[─━│┃┌┐└┘├┤┬┴┼╭╮╯╰╔╗╚╝╠╣╦╩╬═║·]//g' {}

[group('setup')]
init:
    cargo fetch

[group('setup')]
sync:
    cargo fetch

[group('setup')]
setup_sanitizer:
    rustup install nightly
    rustup component add rust-src --toolchain nightly-x86_64-unknown-linux-gnu
    rustup component add llvm-tools-preview --toolchain nightly-x86_64-unknown-linux-gnu

[group('release')]
binaries:
    rm binaries -r || true
    mkdir binaries
    scripts/timed.sh binaries cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.28
    cp target/x86_64-unknown-linux-gnu/release/dcmki_viewer binaries/linux_dcmki_viewer

    scripts/timed.sh binaries cargo build --release --target x86_64-pc-windows-gnu
    cp target/x86_64-pc-windows-gnu/release/dcmki_viewer.exe binaries/windows_dcmki_viewer.exe


# clippy autofix without formatting, for the edit loop
[group('fix')]
fix-noformat:
    scripts/timed.sh fix-noformat cargo clippy --fix --allow-dirty --allow-staged --all-features --all-targets

# checks only: formatting and clippy as errors
[group('fix')]
lint:
    scripts/timed.sh lint cargo fmt --all --check
    scripts/timed.sh lint cargo clippy --workspace --all-features --all-targets -- -D warnings

[group('test')]
test:
    scripts/timed.sh test cargo test --all-features --all-targets

# read-only health check
[group('setup')]
doctor:
    #!/usr/bin/env bash
    set +e
    fail=0
    # Pokazuje wersje (pierwsza linia stdout+stderr polecenia), nie tylko OK/BRAK - inaczej
    # "jest" potrafi znaczyc zbyt stara, zeby cokolwiek z tego dzialalo.
    check() {
        local name="$1"; shift
        local out
        if out="$("$@" 2>&1)"; then
            printf "  [OK]   %-32s %s\n" "$name" "$(head -n1 <<<"$out")"
        else
            printf "  [BRAK] %s\n" "$name"
            fail=$((fail + 1))
        fi
    }
    info() {
        local name="$1"; shift
        local out
        if out="$("$@" 2>&1)"; then
            printf "  [OK]   %-32s %s\n" "$name" "$(head -n1 <<<"$out")"
        else
            printf "  [-]    %s (opcjonalne)\n" "$name"
        fi
    }

    echo "Toolchain Rust:"
    check "rustc"              rustc --version
    check "cargo"              cargo --version
    check "toolchain nightly"  rustup run nightly rustc --version
    check "rustfmt (nightly)"  rustup run nightly cargo fmt --version
    check "clippy"             cargo clippy --version
    check "cargo-edit (cargo upgrade)" cargo upgrade --version

    echo ""
    echo "Narzędzia opcjonalne (potrzebne tylko do konkretnych recipe):"
    info "samply"                          samply --version
    info "heaptrack"                       heaptrack --version
    info "perf"                            perf --version
    info "llvm-symbolizer (do 'just runs')" bash -c "command -v llvm-symbolizer"
    info "nightly: rust-src (do 'just runs')" bash -c "rustup component list --toolchain nightly --installed | grep -q rust-src"
    info "nightly: llvm-tools-preview (do 'just runs')" bash -c "rustup component list --toolchain nightly --installed | grep -q llvm-tools"

    echo ""
    echo "Cross-kompilacja (do 'just binaries'):"
    info "cargo-zigbuild"                       cargo-zigbuild --version
    info "zig"                                  zig version
    info "target x86_64-unknown-linux-gnu"      bash -c "rustup target list --installed | grep -q x86_64-unknown-linux-gnu"
    info "target x86_64-pc-windows-gnu"         bash -c "rustup target list --installed | grep -q x86_64-pc-windows-gnu"
    info "mingw-w64 (x86_64-w64-mingw32-gcc)"   bash -c "command -v x86_64-w64-mingw32-gcc"

    echo ""
    if [ "$fail" -eq 0 ]; then
        echo "Wszystko OK."
    else
        echo "$fail wymaganych narzędzi brakuje - uruchom 'just setup', żeby je zainstalować."
        exit 1
    fi

# installs whatever `doctor` flagged as missing
[group('setup')]
setup:
    #!/usr/bin/env bash
    set -e
    # Installs nightly only when missing - updating it is `rustup update`'s job, not setup's.
    rustup toolchain list | grep -q '^nightly' || rustup toolchain install nightly --profile minimal
    rustup component add rustfmt rust-src llvm-tools-preview --toolchain nightly
    rustup component add clippy
    command -v cargo-upgrade >/dev/null 2>&1 || cargo install cargo-edit --locked

    rustup target add x86_64-unknown-linux-gnu
    rustup target add x86_64-pc-windows-gnu
    command -v cargo-zigbuild >/dev/null 2>&1 || cargo install cargo-zigbuild --locked

    # No sudo needed: unpacks straight into ~/.cargo, which is already on PATH. Pinned to
    # x86_64-linux - bump the version or adjust the tarball name for other platforms.
    if ! command -v zig >/dev/null 2>&1; then
        zig_version="0.16.0"
        zig_home="$HOME/.cargo/zig-x86_64-linux-${zig_version}"
        mkdir -p "$HOME/.cargo/bin"
        if [ ! -x "$zig_home/zig" ]; then
            curl -fsSL "https://ziglang.org/download/${zig_version}/zig-x86_64-linux-${zig_version}.tar.xz" \
                | tar -C "$HOME/.cargo" -xJf -
        fi
        ln -sf "$zig_home/zig" "$HOME/.cargo/bin/zig"
    fi

    if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
        echo "mingw-w64 nie znaleziony - zainstaluj: sudo apt install gcc-mingw-w64-x86-64"
    fi

    echo "Gotowe - uruchom 'just doctor', żeby zweryfikować."

# the zelazo port is its own cargo workspace: its recipes are in zelazo_gui/justfile
[group('zelazo')]
zelazo *args:
    cd zelazo_gui && just {{args}}

# the fixture files both viewers are compared on
[group('compare')]
fixture:
    cargo run -q --example make_fixture --features fixture -- tmp/compare/fixture

# screens of the Slint viewer and of the zelazo one side by side in data_storer (project dcmki-viewer-screens); needs Xvfb, xdotool and imagemagick
[group('compare')]
compare: fixture
    cargo build
    cd zelazo_gui && cargo build
    bash scripts/compare/zelazo_shots.sh tmp/compare/zelazo tmp/compare/fixture
    bash scripts/compare/slint_shots.sh tmp/compare/slint tmp/compare/fixture
    python3 scripts/compare/upload.py --variant dark tmp/compare/slint tmp/compare/zelazo

# only the screens of the zelazo viewer, to look at them (tmp/compare/zelazo)
[group('compare')]
screens: fixture
    cd zelazo_gui && cargo build
    bash scripts/compare/zelazo_shots.sh tmp/compare/zelazo tmp/compare/fixture
