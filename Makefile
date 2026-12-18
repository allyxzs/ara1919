.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1919 demo
serve: build
	./bin/ara1919 serve
grafico: build
	./bin/ara1919 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1919 grafico /tmp/ara1919-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1919-grafico-check.svg
	./bin/ara1919 demo > /dev/null
	./bin/ara1919 freshness exemplo/pescado.json > /dev/null
clean:
	cargo clean
