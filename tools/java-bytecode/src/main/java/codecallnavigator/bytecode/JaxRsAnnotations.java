package codecallnavigator.bytecode;

import java.util.Objects;
import java.util.stream.Stream;

import javax.lang.model.element.AnnotationMirror;
import javax.lang.model.element.Element;
import javax.lang.model.element.ExecutableElement;

final class JaxRsAnnotations {
    private final CompilerAnnotations compiler;
    private final String namespace;

    JaxRsAnnotations(CompilerAnnotations compiler, String namespace) {
        this.compiler = compiler;
        this.namespace = namespace;
    }

    boolean available() {
        return compiler.external(namespace + ".Path") != null
                && compiler.external(namespace + ".HttpMethod") != null;
    }

    String path(Element element) {
        return value(compiler.annotation(element, namespace + ".Path"));
    }

    JaxRsRoutePolicy.MethodAnnotations method(ExecutableElement method) {
        var annotations = method.getAnnotationMirrors();
        var verbs = annotations.stream().map(this::verb).filter(Objects::nonNull).sorted().toList();
        boolean declared = !verbs.isEmpty()
                || Stream.concat(annotations.stream(), method.getParameters().stream()
                        .flatMap(parameter -> parameter.getAnnotationMirrors().stream()))
                        .anyMatch(this::jaxRsAnnotation);
        return new JaxRsRoutePolicy.MethodAnnotations(declared, path(method), verbs);
    }

    private boolean jaxRsAnnotation(AnnotationMirror annotation) {
        var declaration = annotation.getAnnotationType().asElement();
        var annotationPackage = compiler.task.getElements().getPackageOf(declaration);
        if (annotationPackage == null) return false;
        var owner = annotationPackage.getQualifiedName().toString();
        return (owner.equals(namespace) || owner.startsWith(namespace + "."))
                || verb(annotation) != null;
    }

    private String verb(AnnotationMirror annotation) {
        return value(compiler.annotation(annotation.getAnnotationType().asElement(), namespace + ".HttpMethod"));
    }

    private String value(AnnotationMirror annotation) {
        if (annotation == null) return null;
        var value = compiler.values(annotation).get("value");
        return value != null && value.getValue() instanceof String text ? text : null;
    }
}
