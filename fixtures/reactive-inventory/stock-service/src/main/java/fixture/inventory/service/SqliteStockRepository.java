package fixture.inventory.service;

import fixture.inventory.generated.StockKey;
import fixture.inventory.generated.StockRow;
import jakarta.inject.Singleton;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.SQLException;
import reactor.core.publisher.Mono;
import reactor.core.scheduler.Schedulers;

@Singleton
public final class SqliteStockRepository {
    private static final String SCHEMA = """
        CREATE TABLE IF NOT EXISTS stock (
            sku TEXT PRIMARY KEY NOT NULL,
            quantity INTEGER NOT NULL CHECK (quantity >= 0)
        )
        """;
    private static final String UPSERT = """
        INSERT INTO stock (sku, quantity) VALUES (?, ?)
        ON CONFLICT (sku) DO UPDATE SET quantity = excluded.quantity
        """;
    private static final String SELECT = "SELECT sku, quantity FROM stock WHERE sku = ?";

    private final String url = "jdbc:sqlite:" + System.getProperty("stock.fixture.database", "stock.sqlite3");

    public Mono<StockRow> write(StockRow row) {
        return Mono.fromCallable(() -> upsert(row)).subscribeOn(Schedulers.boundedElastic());
    }

    public Mono<StockRow> read(StockKey key) {
        return Mono.fromCallable(() -> find(key)).subscribeOn(Schedulers.boundedElastic());
    }

    private StockRow upsert(StockRow row) throws SQLException {
        try (Connection connection = DriverManager.getConnection(url)) {
            ensureTable(connection);
            try (var statement = connection.prepareStatement(UPSERT)) {
                statement.setString(1, row.getSku());
                statement.setInt(2, row.getQuantity());
                statement.executeUpdate();
                return row;
            }
        }
    }

    private StockRow find(StockKey key) throws SQLException {
        try (Connection connection = DriverManager.getConnection(url)) {
            ensureTable(connection);
            try (var statement = connection.prepareStatement(SELECT)) {
                statement.setString(1, key.getSku());
                try (var result = statement.executeQuery()) {
                    if (result.next()) {
                        return new StockRow().sku(result.getString("sku")).quantity(result.getInt("quantity"));
                    }
                    return null;
                }
            }
        }
    }

    private static void ensureTable(Connection connection) throws SQLException {
        try (var statement = connection.createStatement()) {
            statement.executeUpdate(SCHEMA);
        }
    }
}
