package fixture.inventory.contract;

import lombok.Builder;
import lombok.Value;

@Value
@Builder
public class StockItem {
    String sku;
    int quantity;
}
