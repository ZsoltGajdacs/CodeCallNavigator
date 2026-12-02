package fixture.inventory.service;

import fixture.inventory.contract.StockItem;
import fixture.inventory.generated.StockRow;
import org.mapstruct.Mapper;
import org.mapstruct.MappingConstants;
import org.mapstruct.ReportingPolicy;

@Mapper(componentModel = MappingConstants.ComponentModel.JAKARTA, unmappedTargetPolicy = ReportingPolicy.ERROR)
public interface StockWriteMapper {
    StockRow toRow(StockItem item);

    StockItem toItem(StockRow row);
}
