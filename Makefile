.PHONY: generate-data
generate-data:
	cd ./1brc && \
    ./mvnw clean verify && \
    ./create_measurements.sh 1000000000
