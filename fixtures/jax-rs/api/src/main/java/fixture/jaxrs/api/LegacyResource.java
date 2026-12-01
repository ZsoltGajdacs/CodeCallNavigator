package fixture.jaxrs.api;

import javax.ws.rs.GET;
import javax.ws.rs.Path;
import javax.ws.rs.PathParam;

@Path("/legacy")
public interface LegacyResource {
    @GET
    @Path("{id}")
    String lookup(@PathParam("id") String id);

    String lookup(int id);
}
