package fixture.jaxrs.server;

import fixture.jaxrs.api.ModernResource;
import fixture.jaxrs.server.services.LookupService;
import jakarta.ws.rs.Path;

@Path("/modern")
public final class ModernHandler implements ModernResource {
    @Override
    public String lookup(String term) {
        return LookupService.read(term.trim());
    }
}
