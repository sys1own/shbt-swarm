# Root Makefile for sys1own/shbt-swarm
# Builds & verifies the C11 microkernel, Rust crates, 202 Z3 SMT theorems (45 scripts), 532 HIL gates, and dual LaTeX PDFs (swarm.pdf + docs/operators.pdf).

PYTHON ?= python3
CC     ?= gcc
CFLAGS := -std=c11 -Wall -Wextra -Werror -Wpadded -O2 -Iinclude -Ikernel/include

.PHONY: all c11-test rust-test z3-proofs audit pdf clean

all: c11-test z3-proofs rust-test audit

c11-test:
	$(MAKE) -C kernel test

z3-proofs:
	set -e; for f in formal/*.py; do echo "== $$f"; $(PYTHON) $$f; done

rust-test:
	cargo check --workspace --all-targets
	cargo clippy --workspace --all-targets -- -D warnings
	cargo test --workspace --release

audit:
	cargo run --release -p shbt-swarm-cli --bin swarm-audit

pdf: audit
	TEXINPUTS=".:docs:" pdflatex -interaction=nonstopmode -halt-on-error -jobname=swarm docs/main.tex && TEXINPUTS=".:docs:" pdflatex -interaction=nonstopmode -halt-on-error -jobname=swarm docs/main.tex && TEXINPUTS=".:docs:" pdflatex -interaction=nonstopmode -halt-on-error -jobname=swarm docs/main.tex
	cp swarm.pdf docs/swarm.pdf
	TEXINPUTS=".:docs:" pdflatex -interaction=nonstopmode -halt-on-error -jobname=operators docs/operators.tex && TEXINPUTS=".:docs:" pdflatex -interaction=nonstopmode -halt-on-error -jobname=operators docs/operators.tex && TEXINPUTS=".:docs:" pdflatex -interaction=nonstopmode -halt-on-error -jobname=operators docs/operators.tex
	cp operators.pdf docs/operators.pdf
	rm -f swarm.aux swarm.log swarm.out swarm.toc operators.aux operators.log operators.out operators.toc

clean:
	$(MAKE) -C kernel clean
	cargo clean
