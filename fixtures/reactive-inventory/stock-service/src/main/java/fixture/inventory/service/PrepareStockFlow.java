package fixture.inventory.service;

import fixture.inventory.contract.StockItem;
import jakarta.inject.Inject;
import jakarta.inject.Named;
import jakarta.inject.Singleton;
import java.util.Map;
import reactor.core.publisher.Mono;

@Singleton
public final class PrepareStockFlow {
    private final NormalizeStockStep normalizeStep;
    private final StockStep mapStep;

    @Inject
    public PrepareStockFlow(NormalizeStockStep normalizeStep, @Named("map-stock") StockStep mapStep) {
        this.normalizeStep = normalizeStep;
        this.mapStep = mapStep;
    }

    public Mono<Map<String, Object>> run(String sku, int quantity) {
        return Mono.just(Map.<String, Object>of(StockContext.SKU, sku, StockContext.QUANTITY, quantity))
            .flatMap(normalizeStep::execute)
            .flatMap(mapStep::execute);
    }

    static StockItem.StockItemBuilder builderFor(String sku, int quantity) {
        return StockItem.builder().sku(sku).quantity(quantity);
    }
}
