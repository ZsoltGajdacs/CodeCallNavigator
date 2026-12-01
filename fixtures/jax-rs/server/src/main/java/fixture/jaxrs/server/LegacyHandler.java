package fixture.jaxrs.server;

import fixture.jaxrs.api.LegacyResource;
import fixture.jaxrs.server.services.LookupService;

public final class LegacyHandler implements LegacyResource {
    @Override
    public String lookup(String id) {
        return LookupService.read(formatId(id));
    }

    @Override
    public String lookup(int id) {
        return Integer.toString(id);
    }

    private String formatId(String id) {
        return id.trim();
    }
}
