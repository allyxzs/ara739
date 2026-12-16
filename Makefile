# ARA 739 — Emulador de Dispositivos
.PHONY: build test demo simular dispositivos serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara739 demo

simular: build
	./bin/ara739 simular exemplo/cenario.json

dispositivos: build
	./bin/ara739 dispositivos

serve: build
	./bin/ara739 serve

grafico: build
	./bin/ara739 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara739 grafico .grafico-check.svg
	diff assets/grafico.svg .grafico-check.svg
	rm -f .grafico-check.svg
	./bin/ara739 demo > /dev/null
	./bin/ara739 simular exemplo/cenario.json > /dev/null

clean:
	cargo clean
