.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1527 demo
grafico: build
	./bin/ara1527 grafico assets/grafico.svg
serve: build
	./bin/ara1527 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1527 grafico /tmp/ara1527-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1527-grafico-check.svg
	./bin/ara1527 demo > /dev/null
	./bin/ara1527 calculate exemplo/heranca.json > /dev/null
clean:
	cargo clean
