.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1059 demo
serve: build
	./bin/ara1059 serve
grafico: build
	./bin/ara1059 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1059 grafico /tmp/ara1059-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1059-grafico-check.svg
	./bin/ara1059 demo > /dev/null
	./bin/ara1059 simulate exemplo/cenario.json > /dev/null
clean:
	cargo clean
