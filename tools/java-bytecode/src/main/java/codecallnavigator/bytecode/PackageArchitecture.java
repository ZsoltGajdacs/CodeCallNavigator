package codecallnavigator.bytecode;

import com.sun.source.tree.CompilationUnitTree;
import com.sun.source.util.JavacTask;
import com.sun.source.util.TreePath;
import com.sun.source.util.Trees;
import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.file.Path;
import java.util.List;
import java.util.TreeSet;
import javax.lang.model.element.AnnotationMirror;
import javax.lang.model.element.TypeElement;
import javax.lang.model.element.VariableElement;
import javax.lang.model.type.DeclaredType;
import javax.lang.model.type.TypeKind;

/** Keeps package contracts separate from declarations on classes. */
final class PackageArchitecture {
    private static final String APPLICATION_MODULE = "org.springframework.modulith.ApplicationModule";
    private PackageArchitecture() {}

    static void write(List<CompilationUnitTree> units, JavacTask task, BufferedWriter writer) throws IOException {
        Trees trees = Trees.instance(task);
        for (var unit : units) {
            if (unit.getPackageName() == null) continue;
            var source = Path.of(unit.getSourceFile().toUri()).toAbsolutePath().normalize();
            var annotations = annotations(trees, unit);
            if (!annotations.isEmpty()) {
                ContextTsv.write(writer, "architecture-package", source, unit.getPackageName(),
                        String.join(",", annotations), modulePolicy(task, unit), "", "", "", "");
            }
        }
    }

    private static String modulePolicy(JavacTask task, CompilationUnitTree unit) {
        var owner = task.getElements().getPackageElement(unit.getPackageName().toString());
        if (owner == null) return "";
        for (var annotation : owner.getAnnotationMirrors()) {
            if (isApplicationModule(annotation)) return moduleType(task, annotation);
        }
        return "";
    }

    private static boolean isApplicationModule(AnnotationMirror annotation) {
        return annotation.getAnnotationType().asElement() instanceof TypeElement type
                && type.getQualifiedName().contentEquals(APPLICATION_MODULE);
    }

    private static String moduleType(JavacTask task, AnnotationMirror annotation) {
        for (var entry : task.getElements().getElementValuesWithDefaults(annotation).entrySet()) {
            if (entry.getKey().getSimpleName().contentEquals("type")) return openFlag(entry.getValue().getValue());
        }
        return "";
    }

    private static String openFlag(Object value) {
        if (!(value instanceof VariableElement type)) return "";
        return switch (type.getSimpleName().toString()) {
            case "OPEN" -> "true";
            case "CLOSED" -> "false";
            default -> "";
        };
    }

    private static TreeSet<String> annotations(Trees trees, CompilationUnitTree unit) {
        var names = new TreeSet<String>();
        for (var annotation : unit.getPackageAnnotations()) {
            var type = trees.getTypeMirror(TreePath.getPath(unit, annotation.getAnnotationType()));
            if (!(type instanceof DeclaredType declared) || declared.getKind() != TypeKind.DECLARED) continue;
            if (declared.asElement() instanceof TypeElement declaration) {
                names.add(declaration.getQualifiedName().toString());
            }
        }
        return names;
    }
}
