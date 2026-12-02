package fixture.inventory.service;

import fixture.inventory.contract.StockItem;
import fixture.inventory.generated.StockRow;
import jakarta.inject.Inject;
import jakarta.inject.Named;
import jakarta.inject.Singleton;
import java.util.Map;
import reactor.core.publisher.Mono;

@Named("map-stock")
@Singleton
public final class MapStockStep implements StockStep {
    private final StockWriteMapper mapper;

    @Inject
    public MapStockStep(StockWriteMapper mapper) {
        this.mapper = mapper;
    }

    @Override
    public Mono<Map<String, Object>> execute(Map<String, Object> context) {
        String sku = (String) context.get(StockContext.SKU);
        int quantity = (Integer) context.get(StockContext.QUANTITY);
        StockItem item = PrepareStockFlow.builderFor(sku, quantity).build();
        StockRow row = mapper.toRow(item);
        return Mono.just(Map.of(StockContext.ROW, row));
    }
}
