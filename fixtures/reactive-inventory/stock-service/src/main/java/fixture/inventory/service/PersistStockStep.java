package fixture.inventory.service;

import jakarta.inject.Inject;
import jakarta.inject.Named;
import jakarta.inject.Singleton;
import java.util.Map;
import reactor.core.publisher.Mono;

@Named("persist-stock")
@Singleton
public final class PersistStockStep implements StockStep {
    private final SqliteStockRepository repository;

    @Inject
    public PersistStockStep(SqliteStockRepository repository) {
        this.repository = repository;
    }

    @Override
    public Mono<Map<String, Object>> execute(Map<String, Object> context) {
        return repository.write(StockContext.row(context)).thenReturn(context);
    }
}
