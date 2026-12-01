package codecallnavigator.bytecode;

import com.sun.source.util.JavacTask;
import com.sun.source.util.TreePath;
import java.io.IOException;
import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import javax.lang.model.element.ElementKind;
import javax.lang.model.element.ExecutableElement;
import javax.lang.model.element.Modifier;
import javax.lang.model.element.TypeElement;
import javax.lang.model.util.ElementFilter;
import javax.lang.model.util.Elements;
import javax.lang.model.util.Types;

final class JaxRsHttp {
    private final CompilerAnnotations compiler;
    private final Elements elements;
    private final Types types;
    private final CompiledTypes compiled;
    private final HttpRouteWriter routes;

    JaxRsHttp(JavacTask task, CompiledTypes compiled, HttpRouteWriter routes) {
        compiler = new CompilerAnnotations(task);
        elements = task.getElements();
        types = task.getTypes();
        this.compiled = compiled;
        this.routes = routes;
    }

    void write(List<TreePath> declarations) throws IOException {
        for (var namespace : List.of("javax.ws.rs", "jakarta.ws.rs")) {
            var annotations = new JaxRsAnnotations(compiler, namespace);
            if (annotations.available()) writeResources(declarations, annotations);
        }
    }

    private void writeResources(List<TreePath> declarations, JaxRsAnnotations annotations) throws IOException {
        for (var declaration : declarations) {
            if (compiler.trees.getElement(declaration) instanceof TypeElement owner && isConcreteClass(owner)) {
                writeResource(owner, annotations);
            }
        }
    }

    private boolean isConcreteClass(TypeElement owner) {
        return owner.getKind().isClass() && !owner.getModifiers().contains(Modifier.ABSTRACT);
    }

    private void writeResource(TypeElement owner, JaxRsAnnotations annotations) throws IOException {
        String classPath = annotations.path(owner);
        var hierarchy = hierarchy(owner);
        var resourceInterfaces = hierarchy.interfaces().stream()
                .filter(contract -> annotations.path(contract) != null).toList();
        if (classPath == null && resourceInterfaces.isEmpty()) return;
        for (var method : ElementFilter.methodsIn(elements.getAllMembers(owner))) {
            if (!isConcreteMethod(method)) continue;
            var contracts = resourceInterfaces.stream()
                    .filter(contract -> overridesContract(method, contract, owner)).toList();
            if (classPath == null && contracts.isEmpty()) continue;
            var interfaces = classPath == null
                    ? contractHierarchy(hierarchy.interfaces(), contracts) : hierarchy.interfaces();
            var declarations = new JaxRsRoutePolicy.Declarations(annotations.method(method),
                    superDeclarations(method, owner, hierarchy, annotations),
                    interfaceDeclarations(method, owner, interfaces, annotations));
            var paths = contracts.stream().map(annotations::path).toList();
            var resource = new JaxRsRoutePolicy.ResourcePaths(classPath, paths);
            emit(owner, method, JaxRsRoutePolicy.resolve(resource, declarations));
        }
    }

    private List<TypeElement> contractHierarchy(List<TypeElement> interfaces, List<TypeElement> contracts) {
        // A path on one interface must not pick up method annotations from another branch.
        return interfaces.stream()
                .filter(candidate -> contracts.stream().anyMatch(contract -> related(contract, candidate)))
                .toList();
    }

    private boolean related(TypeElement left, TypeElement right) {
        var leftType = types.erasure(left.asType());
        var rightType = types.erasure(right.asType());
        return types.isSubtype(leftType, rightType) || types.isSubtype(rightType, leftType);
    }

    private boolean isConcreteMethod(ExecutableElement method) {
        var modifiers = method.getModifiers();
        return method.getEnclosingElement().getKind().isClass()
                && modifiers.contains(Modifier.PUBLIC)
                && !modifiers.contains(Modifier.STATIC)
                && !modifiers.contains(Modifier.ABSTRACT);
    }

    private boolean overridesContract(ExecutableElement method, TypeElement contract, TypeElement owner) {
        return ElementFilter.methodsIn(elements.getAllMembers(contract)).stream()
                .anyMatch(candidate -> elements.overrides(method, candidate, owner));
    }

    private List<JaxRsRoutePolicy.MethodAnnotations> superDeclarations(ExecutableElement method,
            TypeElement owner, Hierarchy hierarchy, JaxRsAnnotations annotations) {
        return hierarchy.superclasses().stream().flatMap(parent -> ElementFilter.methodsIn(parent.getEnclosedElements()).stream())
                .filter(candidate -> elements.overrides(method, candidate, owner)).map(annotations::method).toList();
    }

    private List<JaxRsRoutePolicy.MethodAnnotations> interfaceDeclarations(ExecutableElement method,
            TypeElement owner, List<TypeElement> interfaces, JaxRsAnnotations annotations) {
        var candidates = interfaces.stream()
                .flatMap(parent -> ElementFilter.methodsIn(parent.getEnclosedElements()).stream())
                .filter(candidate -> elements.overrides(method, candidate, owner))
                .map(candidate -> new InterfaceMethod(candidate, annotations.method(candidate)))
                .filter(candidate -> candidate.annotations().declared()).toList();
        return candidates.stream()
                .filter(candidate -> candidates.stream().noneMatch(other -> overrides(other, candidate)))
                .map(InterfaceMethod::annotations).toList();
    }

    private boolean overrides(InterfaceMethod child, InterfaceMethod parent) {
        return elements.overrides(child.method(), parent.method(), (TypeElement) child.method().getEnclosingElement());
    }

    private Hierarchy hierarchy(TypeElement owner) {
        var superclasses = new ArrayList<TypeElement>();
        var interfaces = new LinkedHashSet<TypeElement>();
        for (TypeElement current = owner; current != null;
                current = types.asElement(current.getSuperclass()) instanceof TypeElement parent ? parent : null) {
            if (!current.equals(owner)) superclasses.add(current);
            collectInterfaces(current, interfaces);
        }
        return new Hierarchy(superclasses, List.copyOf(interfaces));
    }

    private void collectInterfaces(TypeElement owner, Set<TypeElement> interfaces) {
        for (var type : owner.getInterfaces()) {
            if (types.asElement(type) instanceof TypeElement parent && interfaces.add(parent)) {
                collectInterfaces(parent, interfaces);
            }
        }
    }

    private void emit(TypeElement owner, ExecutableElement method, JaxRsRoutePolicy.Result result) throws IOException {
        switch (result) {
            case JaxRsRoutePolicy.NoEntry ignored -> {}
            case JaxRsRoutePolicy.Diagnostic diagnostic -> diagnostic(owner, method, diagnostic.reason());
            case JaxRsRoutePolicy.Endpoint endpoint -> {
                TreePath site = compiler.trees.getPath(method);
                if (site == null || site.getLeaf().getKind() != com.sun.source.tree.Tree.Kind.METHOD) {
                    diagnostic(owner, method, "jax_rs.handler_source_unavailable");
                    return;
                }
                var signature = SourceSignatures.method(method, compiler.task, compiled);
                var restrictions = endpoint.interfacePath() ? List.of("jax_rs.interface_contract_path") : List.<String>of();
                routes.write("jax_rs", new HttpRouteWriter.Route(site, signature.key(), endpoint.path(),
                        List.of(endpoint.verb()), restrictions));
            }
        }
    }

    private void diagnostic(TypeElement owner, ExecutableElement method, String reason) throws IOException {
        routes.diagnostic(reason + ": " + owner.getQualifiedName() + "." + method);
    }

    private record Hierarchy(List<TypeElement> superclasses, List<TypeElement> interfaces) {}
    private record InterfaceMethod(ExecutableElement method, JaxRsRoutePolicy.MethodAnnotations annotations) {}
}
