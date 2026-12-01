package codecallnavigator.bytecode;

import com.sun.source.tree.ClassTree;
import com.sun.source.tree.IdentifierTree;
import com.sun.source.tree.MemberSelectTree;
import com.sun.source.util.JavacTask;
import com.sun.source.util.TreePath;
import com.sun.source.util.TreePathScanner;
import com.sun.source.util.Trees;
import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.file.Path;
import java.util.List;
import java.util.TreeSet;
import javax.lang.model.element.ExecutableElement;
import javax.lang.model.element.Modifier;
import javax.lang.model.element.NestingKind;
import javax.lang.model.element.TypeElement;
import javax.lang.model.type.DeclaredType;
import javax.lang.model.type.TypeKind;
import javax.lang.model.util.Elements;

/** Captures javac declaration evidence, including compile-time targets before dispatch. */
final class TypeArchitecture {
    private final JavacTask task;
    private final CompiledTypes compiled;
    private final Trees trees;
    private final Elements elements;
    private final BufferedWriter writer;

    TypeArchitecture(JavacTask task, CompiledTypes compiled, BufferedWriter writer) {
        this.task = task;
        this.compiled = compiled;
        trees = Trees.instance(task);
        elements = task.getElements();
        this.writer = writer;
    }

    void write(TreePath path, TypeElement type) throws IOException {
        if (!namedType(type)) return;
        String name = elements.getBinaryName(type).toString();
        var references = new References(path, trees, elements);
        references.scan(path, null);
        references.names.remove(name);
        ContextTsv.write(writer, "architecture-type", source(path), name, String.join(",", implementations(type)),
                String.join(",", references.names), kind(type), visibility(type), "", "");
    }

    void writeMethod(TreePath path, ExecutableElement method) throws IOException {
        if (!(method.getEnclosingElement() instanceof TypeElement type) || !namedType(type)) return;
        var methodFacts = new MethodArchitecture(path, task, compiled);
        var signature = SourceSignatures.method(method, task, compiled);
        var parameters = method.getParameters().stream().map(parameter -> methodFacts.typeName(parameter.asType()))
                .filter(java.util.Objects::nonNull).toList();
        var row = FlowJson.object("name", method.getSimpleName().toString(), "symbol", signature.key(),
                "parameter_types", parameters, "return_type", methodFacts.typeName(method.getReturnType()),
                "referenced_types", List.copyOf(methodFacts.names), "called_types", List.copyOf(methodFacts.calledTypes),
                "called_symbols", List.copyOf(methodFacts.calledSymbols));
        ContextTsv.write(writer, "architecture-method", source(path), elements.getBinaryName(type),
                FlowJson.encode(row), "", "", "", "", "");
    }

    private static String source(TreePath path) {
        return Path.of(path.getCompilationUnit().getSourceFile().toUri()).toAbsolutePath().normalize().toString();
    }

    private static String kind(TypeElement type) {
        return switch (type.getKind()) {
            case INTERFACE -> "interface";
            case CLASS, ENUM, RECORD -> "class";
            default -> "other";
        };
    }

    private static String visibility(TypeElement type) {
        var modifiers = type.getModifiers();
        if (modifiers.contains(Modifier.PUBLIC)) return "public";
        if (modifiers.contains(Modifier.PROTECTED)) return "protected";
        if (modifiers.contains(Modifier.PRIVATE)) return "private";
        return "package";
    }

    private TreeSet<String> implementations(TypeElement type) {
        var implementations = new TreeSet<String>();
        if (type.getKind().isInterface()) return implementations;
        for (var base : type.getInterfaces()) {
            if (base.getKind() != TypeKind.DECLARED) continue;
            if (((DeclaredType) base).asElement() instanceof TypeElement target) {
                implementations.add(elements.getBinaryName(target).toString());
            }
        }
        return implementations;
    }

    private static boolean namedType(TypeElement type) {
        return type.getNestingKind() == NestingKind.TOP_LEVEL || type.getNestingKind() == NestingKind.MEMBER;
    }

    static class References extends TreePathScanner<Void, Void> {
        private final TreePath owner;
        final Trees trees;
        final Elements elements;
        final TreeSet<String> names = new TreeSet<>();

        References(TreePath owner, Trees trees, Elements elements) {
            this.owner = owner;
            this.trees = trees;
            this.elements = elements;
        }

        @Override public Void visitClass(ClassTree tree, Void unused) {
            // Every member type is scanned separately. Local and anonymous
            // classes have no source-stable name for declaration evidence.
            return tree == owner.getLeaf() ? super.visitClass(tree, unused) : null;
        }

        @Override public Void visitIdentifier(IdentifierTree tree, Void unused) {
            addReference();
            return super.visitIdentifier(tree, unused);
        }

        @Override public Void visitMemberSelect(MemberSelectTree tree, Void unused) {
            addReference();
            return super.visitMemberSelect(tree, unused);
        }

        private void addReference() {
            var path = getCurrentPath();
            if (!(trees.getElement(path) instanceof TypeElement type)) return;
            if (!(trees.getTypeMirror(path) instanceof DeclaredType declared)) return;
            if (declared.getKind() == TypeKind.DECLARED && namedType(type)) {
                names.add(elements.getBinaryName(type).toString());
            }
        }
    }
}
