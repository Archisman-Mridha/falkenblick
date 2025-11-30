BINARY_PATH = "./target/release/falkenblick"

.ONESHELL:
.PHONY: generate-data
generate-data:
	cd ./1brc
	./mvnw clean verify
	./create_measurements.sh 1000000000

.PHONY: build
build:
	@cargo build --release

.PHONY: run
run: build
	@time -f "%Us user %Ss system %P cpu %E total" $(BINARY_PATH)

.PHONY: generate-perf-report
generate-perf-report: build
	@perf record --call-graph dwarf $(BINARY_PATH)

.PHONY: show-perf-report
show-perf-report:
	@perf report

.PHONY: show-perf-stats
show-perf-stats:
	@perf stat -d $(BINARY_PATH)
