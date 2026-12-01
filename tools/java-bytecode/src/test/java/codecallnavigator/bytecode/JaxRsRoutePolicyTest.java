package codecallnavigator.bytecode;

import java.util.List;

import static codecallnavigator.bytecode.JaxRsRoutePolicy.*;

final class JaxRsRoutePolicyTest {
    public static void main(String[] args) {
        switch (args[0]) {
            case "paths" -> paths();
            case "inheritance" -> inheritance();
            case "conflicts" -> conflicts();
            case "verbs" -> verbs();
            default -> throw new AssertionError("Unknown case: " + args[0]);
        }
    }

    private static void paths() {
        var get = declared("items/{id}/", "GET");
        expect(new Endpoint("/service/items/{id}/", "GET", false),
                route(new ResourcePaths("/service/", List.of("/contract")), get, List.of(), List.of()));
        expect(new Endpoint("/contract/items/{id}/", "GET", true),
                route(new ResourcePaths(null, List.of("/contract", "/contract/")), get, List.of(), List.of()));
        expect(new Endpoint("/", "GET", false),
                route(new ResourcePaths("", List.of()), declared(null, "GET"), List.of(), List.of()));
        expect(new NoEntry(), route(new ResourcePaths(null, List.of()), get, List.of(), List.of()));
    }

    private static void inheritance() {
        var patch = declared("{item}", "PATCH");
        var put = declared("item", "PUT");
        expect(new Endpoint("/root/{item}", "PATCH", false),
                route(new ResourcePaths("/root", List.of()), MethodAnnotations.NONE, List.of(patch), List.of(put)));
        expect(new Endpoint("/root/item", "PUT", false),
                route(new ResourcePaths("/root", List.of()), MethodAnnotations.NONE, List.of(), List.of(put, put)));
        expect(new NoEntry(), route(new ResourcePaths("/root", List.of()), declared(null),
                List.of(patch), List.of(put)));
        expect(new Endpoint("/root/item", "PUT", false),
                route(new ResourcePaths("/root", List.of()), put, List.of(patch), List.of()));
    }

    private static void conflicts() {
        var get = declared(null, "GET");
        expect(new Diagnostic("jax_rs.conflicting_interface_paths"),
                route(new ResourcePaths(null, List.of("/a", "/b")), get, List.of(), List.of()));
        expect(new Diagnostic("jax_rs.conflicting_interface_methods"),
                route(new ResourcePaths("/root", List.of()), MethodAnnotations.NONE, List.of(),
                        List.of(get, declared(null, "PUT"))));
        expect(new Diagnostic("jax_rs.subresource_locator"),
                route(new ResourcePaths("/root", List.of()), declared("children"), List.of(), List.of()));
    }

    private static void verbs() {
        expect(new Endpoint("/root", "M-SEARCH", false),
                route(new ResourcePaths("/root", List.of()), declared(null, "M-SEARCH"), List.of(), List.of()));
        expect(new Diagnostic("jax_rs.invalid_http_method"),
                route(new ResourcePaths("/root", List.of()), declared(null, "BAD METHOD"), List.of(), List.of()));
        expect(new Diagnostic("jax_rs.multiple_http_methods"),
                route(new ResourcePaths("/root", List.of()), declared(null, "GET", "POST"), List.of(), List.of()));
    }

    private static Result route(ResourcePaths paths, MethodAnnotations implementation,
            List<MethodAnnotations> superclasses, List<MethodAnnotations> interfaces) {
        return resolve(paths, new Declarations(implementation, superclasses, interfaces));
    }

    private static MethodAnnotations declared(String path, String... methods) {
        return new MethodAnnotations(true, path, List.of(methods));
    }

    private static void expect(Result expected, Result actual) {
        if (!expected.equals(actual)) throw new AssertionError("Expected " + expected + ", got " + actual);
    }
}
