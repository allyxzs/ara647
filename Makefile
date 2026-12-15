# ARA 647 — Sincronizador de Contatos
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara647 demo

serve: build
	./bin/ara647 serve

grafico: build
	./bin/ara647 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara647 grafico /tmp/grafico-647.svg
	diff assets/grafico.svg /tmp/grafico-647.svg
	./bin/ara647 demo > /dev/null
	./bin/ara647 fundir exemplo/celular.vcf exemplo/gmail.csv exemplo/trabalho.vcf > /dev/null
	./bin/ara647 exportar exemplo/celular.vcf exemplo/gmail.csv > /dev/null

clean:
	cargo clean
