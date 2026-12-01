package codecallnavigator.bytecode;

import com.sun.source.util.JavacTask;
import com.sun.source.util.Trees;

import java.util.LinkedHashMap;
import java.util.Map;
import javax.lang.model.element.AnnotationMirror;
import javax.lang.model.element.AnnotationValue;
import javax.lang.model.element.Element;
import javax.lang.model.element.TypeElement;
import javax.lang.model.type.DeclaredType;
import javax.lang.model.type.TypeMirror;

/** Compiler identity and annotation access in one attributed source context. */
final class CompilerAnnotations {
    final JavacTask task;
    final Trees trees;

    CompilerAnnotations(JavacTask task) {
        this.task = task;
        trees = Trees.instance(task);
    }

    TypeElement external(String name) {
        var element = task.getElements().getTypeElement(name);
        return element != null && trees.getPath(element) == null ? element : null;
    }

    boolean is(TypeMirror type, String name) {
        var expected = external(name);
        return expected != null && type instanceof DeclaredType declared && declared.asElement().equals(expected);
    }

    AnnotationMirror annotation(Element element, String name) {
        return element.getAnnotationMirrors().stream()
                .filter(annotation -> is(annotation.getAnnotationType(), name))
                .findFirst().orElse(null);
    }

    Map<String, AnnotationValue> values(AnnotationMirror annotation) {
        Map<String, AnnotationValue> values = new LinkedHashMap<>();
        task.getElements().getElementValuesWithDefaults(annotation)
                .forEach((member, value) -> values.put(member.getSimpleName().toString(), value));
        return values;
    }
}
