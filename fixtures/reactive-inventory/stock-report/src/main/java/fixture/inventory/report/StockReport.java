package fixture.inventory.report;

import fixture.inventory.contract.StockItem;
import fixture.inventory.generated.StockKey;
import fixture.inventory.generated.StockRow;
import org.mapstruct.factory.Mappers;
import reactor.core.publisher.Flux;

public final class StockReport {
    private final StockReportMapper mapper = Mappers.getMapper(StockReportMapper.class);

    public Flux<StockItem> summarizeAll(Iterable<StockRow> rows) {
        return Flux.fromIterable(rows).map(this::summarize);
    }

    public StockItem summarize(StockRow row) {
        return mapper.toItem(new StockKey().sku(row.getSku()), row);
    }
}
