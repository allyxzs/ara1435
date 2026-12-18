.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1435 demo
serve: build
	./bin/ara1435 serve
grafico: build
	./bin/ara1435 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1435 grafico /tmp/ara1435-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1435-grafico-check.svg
	./bin/ara1435 demo > /dev/null
	./bin/ara1435 explore exemplo/ondas.json > /dev/null
clean:
	cargo clean
