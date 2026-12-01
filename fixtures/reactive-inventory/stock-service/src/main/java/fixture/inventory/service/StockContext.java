package fixture.inventory.service;

import fixture.inventory.generated.StockRow;
import java.util.Map;

final class StockContext {
    static final String SKU = "sku";
    static final String QUANTITY = "quantity";
    static final String ROW = "stockRow";

    private StockContext() {}

    static StockRow row(Map<String, Object> context) {
        return (StockRow) context.get(ROW);
    }
}
