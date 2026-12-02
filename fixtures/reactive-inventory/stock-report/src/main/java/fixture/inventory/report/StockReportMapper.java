package fixture.inventory.report;

import fixture.inventory.contract.StockItem;
import fixture.inventory.generated.StockKey;
import fixture.inventory.generated.StockRow;
import org.mapstruct.Mapper;
import org.mapstruct.Mapping;
import org.mapstruct.ReportingPolicy;

@Mapper(unmappedTargetPolicy = ReportingPolicy.ERROR)
public interface StockReportMapper {
    @Mapping(target = "sku", source = "key.sku")
    @Mapping(target = "quantity", source = "row.quantity")
    StockItem toItem(StockKey key, StockRow row);
}
