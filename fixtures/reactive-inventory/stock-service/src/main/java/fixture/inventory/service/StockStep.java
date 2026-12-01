package fixture.inventory.service;

import java.util.Map;
import reactor.core.publisher.Mono;

public interface StockStep {
    Mono<Map<String, Object>> execute(Map<String, Object> context);
}
