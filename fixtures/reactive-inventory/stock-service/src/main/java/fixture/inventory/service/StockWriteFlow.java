package fixture.inventory.service;

import fixture.inventory.contract.StockItem;
import jakarta.inject.Inject;
import jakarta.inject.Named;
import jakarta.inject.Singleton;
import reactor.core.publisher.Mono;

@Singleton
public final class StockWriteFlow {
    private final PrepareStockFlow preparation;
    private final StockStep persistStep;
    private final StockWriteMapper mapper;

    @Inject
    public StockWriteFlow(
        PrepareStockFlow preparation,
        @Named("persist-stock") StockStep persistStep,
        StockWriteMapper mapper
    ) {
        this.preparation = preparation;
        this.persistStep = persistStep;
        this.mapper = mapper;
    }

    public Mono<StockItem> run(String sku, int quantity) {
        return preparation.run(sku, quantity)
            .flatMap(persistStep::execute)
            .map(StockContext::row)
            .map(mapper::toItem);
    }
}
