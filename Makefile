# ARA 755 — Gravador de APIs
.PHONY: build test demo reproduzir mascarar serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara755 demo

reproduzir: build
	./bin/ara755 reproduzir exemplo/fita.json exemplo/fita-atual.json || test $$? -eq 2

mascarar: build
	./bin/ara755 mascarar exemplo/fita.json

serve: build
	./bin/ara755 serve

grafico: build
	./bin/ara755 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara755 grafico /tmp/grafico-755.svg
	diff assets/grafico.svg /tmp/grafico-755.svg
	./bin/ara755 demo > /dev/null

clean:
	cargo clean
