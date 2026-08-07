BINARY     := kube-meltdown
TARGET_DIR := target

.PHONY: all build run test fmt clippy check clean install

all: build

## Compila o binário em modo debug.
build:
	cargo build

## Roda o jogo.
run:
	cargo run

## Roda os testes unitários.
test:
	cargo test

## Aplica o formatador automático do Rust.
fmt:
	cargo fmt

## Verifica a formatação sem alterar arquivos.
fmt-check:
	cargo fmt -- --check

## Lint com clippy, tratando warnings como erro.
clippy:
	cargo clippy --all-targets -- -D warnings

## Verifica se o código compila (sem gerar binário).
check:
	cargo check

## Compila em modo release.
release:
	cargo build --release

## Instala o binário em ~/.cargo/bin.
install:
	cargo install --path . --force

## Remove artefatos de build.
clean:
	cargo clean
	rm -rf $(TARGET_DIR)
