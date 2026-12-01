package codecallnavigator.bytecode;

import com.sun.source.tree.LambdaExpressionTree;
import com.sun.source.tree.MethodInvocationTree;
import com.sun.source.tree.NewClassTree;
import com.sun.source.util.JavacTask;
import com.sun.source.util.TreePath;
import com.sun.source.util.Trees;
import java.io.IOException;
import java.util.TreeSet;
import javax.lang.model.element.ExecutableElement;
import javax.lang.model.element.TypeElement;
import javax.lang.model.type.DeclaredType;
import javax.lang.model.type.TypeKind;
import javax.lang.model.type.TypeMirror;

/** Keeps dependencies on the operation that owns them, before runtime dispatch. */
final class MethodArchitecture extends TypeArchitecture.References {
    private final JavacTask task;
    private final CompiledTypes compiled;
    final TreeSet<String> calledTypes = new TreeSet<>();
    final TreeSet<String> calledSymbols = new TreeSet<>();

    MethodArchitecture(TreePath path, JavacTask task, CompiledTypes compiled) {
        super(path, Trees.instance(task), task.getElements());
        this.task = task;
        this.compiled = compiled;
        scan(path, null);
    }

    String typeName(TypeMirror type) {
        if (type.getKind() != TypeKind.DECLARED) return null;
        if (type instanceof DeclaredType declaration && declaration.asElement() instanceof TypeElement target) {
            return elements.getBinaryName(target).toString();
        }
        return null;
    }

    @Override public Void visitLambdaExpression(LambdaExpressionTree tree, Void unused) {
        return null;
    }

    @Override public Void visitMethodInvocation(MethodInvocationTree tree, Void unused) {
        addCall();
        return super.visitMethodInvocation(tree, unused);
    }

    @Override public Void visitNewClass(NewClassTree tree, Void unused) {
        addCall();
        return super.visitNewClass(tree, unused);
    }

    private void addCall() {
        if (!(trees.getElement(getCurrentPath()) instanceof ExecutableElement method)
                || !(method.getEnclosingElement() instanceof TypeElement owner)) return;
        String name = typeName(owner.asType());
        if (name == null || name.isEmpty()) return;
        try {
            String symbol = SourceSignatures.method(method, task, compiled).key();
            calledSymbols.add(symbol);
            calledTypes.add(name);
        } catch (IOException ignored) {
            // An unresolvable target supplies no source-dependency evidence.
        }
    }
}
