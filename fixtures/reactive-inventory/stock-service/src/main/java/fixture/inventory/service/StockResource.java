package fixture.inventory.service;

import fixture.inventory.contract.StockItem;
import fixture.inventory.contract.StockRequest;
import fixture.inventory.generated.StockKey;
import jakarta.inject.Inject;
import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.NotFoundException;
import jakarta.ws.rs.PUT;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.PathParam;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.core.MediaType;
import java.util.concurrent.CompletionStage;
import reactor.core.publisher.Mono;

@Path("/stock")
@Consumes(MediaType.APPLICATION_JSON)
@Produces(MediaType.APPLICATION_JSON)
public final class StockResource {
    private final StockWriteFlow writeFlow;
    private final SqliteStockRepository repository;
    private final StockWriteMapper mapper;

    @Inject
    public StockResource(StockWriteFlow writeFlow, SqliteStockRepository repository, StockWriteMapper mapper) {
        this.writeFlow = writeFlow;
        this.repository = repository;
        this.mapper = mapper;
    }

    @PUT
    @Path("/{sku}")
    public CompletionStage<StockItem> put(@PathParam("sku") String sku, StockRequest request) {
        return writeFlow.run(sku, request.quantity()).toFuture();
    }

    @GET
    @Path("/{sku}")
    public CompletionStage<StockItem> get(@PathParam("sku") String sku) {
        StockKey key = new StockKey().sku(NormalizeStockStep.normalizeSku(sku));
        return repository.read(key)
            .map(mapper::toItem)
            .switchIfEmpty(Mono.error(NotFoundException::new))
            .toFuture();
    }
}
