package fixture.inventory.service;

import jakarta.inject.Singleton;
import java.util.Locale;
import java.util.Map;
import reactor.core.publisher.Mono;

@Singleton
public final class NormalizeStockStep implements StockStep {
    @Override
    public Mono<Map<String, Object>> execute(Map<String, Object> context) {
        String sku = normalizeSku((String) context.get(StockContext.SKU));
        int quantity = (Integer) context.get(StockContext.QUANTITY);
        if (quantity < 0) {
            return Mono.error(new IllegalArgumentException("Quantity must be nonnegative"));
        }
        return Mono.just(Map.of(StockContext.SKU, sku, StockContext.QUANTITY, quantity));
    }

    static String normalizeSku(String sku) {
        String normalized = sku.strip().toUpperCase(Locale.ROOT);
        if (normalized.isEmpty()) {
            throw new IllegalArgumentException("SKU is required");
        }
        return normalized;
    }
}
