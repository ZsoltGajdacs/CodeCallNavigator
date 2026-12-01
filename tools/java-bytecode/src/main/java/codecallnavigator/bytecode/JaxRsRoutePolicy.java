package codecallnavigator.bytecode;

import java.util.List;
import java.util.Objects;

/** Selects resource declarations after javac has resolved the relevant methods. */
final class JaxRsRoutePolicy {
    private JaxRsRoutePolicy() {}

    record MethodAnnotations(boolean declared, String path, List<String> verbs) {
        static final MethodAnnotations NONE = new MethodAnnotations(false, null, List.of());
    }

    record Declarations(MethodAnnotations implementation, List<MethodAnnotations> superclasses,
            List<MethodAnnotations> interfaces) {}

    record ResourcePaths(String concrete, List<String> contracts) {
        boolean usesContract() { return concrete == null; }
        List<String> candidates() { return usesContract() ? contracts : List.of(concrete); }
    }

    sealed interface Result permits Endpoint, Diagnostic, NoEntry {}
    record Endpoint(String path, String verb, boolean interfacePath) implements Result {}
    record Diagnostic(String reason) implements Result {}
    record NoEntry() implements Result {}

    static Result resolve(ResourcePaths resource, Declarations declarations) {
        var paths = resource.candidates();
        if (paths.isEmpty()) return new NoEntry();
        var effective = effectiveDeclarations(declarations);
        if (effective.size() > 1) {
            return new Diagnostic("jax_rs.conflicting_interface_methods");
        }
        return endpoint(firstDeclared(effective), paths, resource.usesContract());
    }

    private static List<MethodAnnotations> effectiveDeclarations(Declarations declarations) {
        var implementation = declarations.implementation();
        if (implementation.declared()) return List.of(implementation);
        var parent = firstDeclared(declarations.superclasses());
        if (parent.declared()) return List.of(parent);
        return declarations.interfaces().stream().filter(MethodAnnotations::declared).distinct().toList();
    }

    private static Result endpoint(MethodAnnotations method, List<String> paths, boolean interfacePath) {
        if (method.verbs().isEmpty()) {
            return method.path() == null ? new NoEntry() : new Diagnostic("jax_rs.subresource_locator");
        }
        if (method.verbs().size() > 1) return new Diagnostic("jax_rs.multiple_http_methods");
        String verb = method.verbs().getFirst();
        if (!httpToken(verb)) return new Diagnostic("jax_rs.invalid_http_method");

        var routes = paths.stream().map(path -> join(path, method.path())).distinct().toList();
        if (routes.size() > 1) return new Diagnostic("jax_rs.conflicting_interface_paths");
        return new Endpoint(routes.getFirst(), verb, interfacePath);
    }

    private static MethodAnnotations firstDeclared(List<MethodAnnotations> candidates) {
        return candidates.stream().filter(MethodAnnotations::declared).findFirst().orElse(MethodAnnotations.NONE);
    }

    private static boolean httpToken(String verb) {
        return !verb.isEmpty() && verb.chars().allMatch(c ->
                c >= 'A' && c <= 'Z' || c >= 'a' && c <= 'z' || c >= '0' && c <= '9'
                        || "!#$%&'*+-.^`_|~".indexOf(c) >= 0);
    }

    private static String join(String root, String leaf) {
        String prefix = stripLeadingSlash(root);
        String suffix = stripLeadingSlash(Objects.requireNonNullElse(leaf, ""));
        if (suffix.isEmpty()) return "/" + prefix;
        if (prefix.isEmpty()) return "/" + suffix;
        int end = prefix.length();
        while (end > 0 && prefix.charAt(end - 1) == '/') end--;
        return "/" + prefix.substring(0, end) + "/" + suffix;
    }

    private static String stripLeadingSlash(String path) {
        int start = 0;
        while (start < path.length() && path.charAt(start) == '/') start++;
        return path.substring(start);
    }
}
