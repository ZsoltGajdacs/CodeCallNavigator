package fixture.jaxrs.api;

import jakarta.ws.rs.HttpMethod;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.PathParam;
import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

@Path("/contract-path")
public interface ModernResource {
    @HttpMethod("M-SEARCH")
    @Retention(RetentionPolicy.RUNTIME)
    @Target(ElementType.METHOD)
    @interface Search {}

    @Search
    @Path("query/{term}")
    String lookup(@PathParam("term") String term);
}
