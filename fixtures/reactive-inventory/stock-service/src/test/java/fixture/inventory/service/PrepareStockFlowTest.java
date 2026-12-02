package fixture.inventory.service;

import static org.junit.jupiter.api.Assertions.assertEquals;

import java.time.Duration;
import org.junit.jupiter.api.Test;
import org.mapstruct.factory.Mappers;
import reactor.test.StepVerifier;

final class PrepareStockFlowTest {
    @Test
    void emitsNormalizedStockRow() {
        StockWriteMapper mapper = Mappers.getMapper(StockWriteMapper.class);
        PrepareStockFlow flow = new PrepareStockFlow(new NormalizeStockStep(), new MapStockStep(mapper));

        StepVerifier.create(flow.run("  bolt-42  ", 8))
            .assertNext(context -> {
                var row = StockContext.row(context);
                assertEquals("BOLT-42", row.getSku());
                assertEquals(8, row.getQuantity());
            })
            .expectComplete()
            .verify(Duration.ofSeconds(5));
    }
}
