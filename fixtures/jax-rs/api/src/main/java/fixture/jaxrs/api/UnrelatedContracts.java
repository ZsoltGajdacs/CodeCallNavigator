package fixture.jaxrs.api;

import javax.ws.rs.GET;
import javax.ws.rs.Path;

public interface UnrelatedContracts {
    @Path("/unrelated")
    interface PathOnly {
        String lookup();
    }

    interface VerbOnly {
        @GET
        String lookup();
    }
}
