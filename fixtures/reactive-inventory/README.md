# Reactive inventory fixture

This Maven reactor provides synthetic Java analyzer inputs on JDK 25.

- `stock-contract` owns the HTTP payload types and the Lombok builder.
- `stock-service` provides Jakarta REST GET and PUT on `/stock/{sku}`. Reactor
  composes preparation and persistence steps. The persistence step uses SQLite
  JDBC and schedules blocking database work on bounded elastic workers. An
  optional `stock.fixture.database` system property selects the SQLite file.
- `stock-report` maps stock rows to the same contract with its own mapper.

The service and report each compile their own `StockKey` and `StockRow` classes
from the shared OpenAPI schema. OpenAPI Generator and MapStruct write to each
module's `target/generated-sources` directory. The repository's verification
selector runs the JUnit/StepVerifier preparation test in an isolated copy using
the real steps and generated mapper. The test needs only the public Maven
dependencies and JDK 25.

To run the fixture's Maven tests directly from the repository root, use the
checked-in launcher with its Maven Central settings.

```sh
tools/verification/maven-bin/mvn -f fixtures/reactive-inventory/pom.xml test
```
