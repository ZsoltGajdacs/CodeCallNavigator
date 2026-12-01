package codecallnavigator.bytecode;

import com.sun.source.tree.CompilationUnitTree;
import com.sun.source.util.JavacTask;
import com.sun.source.util.TreePath;
import java.io.BufferedWriter;
import java.io.IOException;
import java.util.IdentityHashMap;
import java.util.List;
import java.util.Map;

final class HttpRouteWriter {
    record Route(TreePath source, String symbol, String path, List<String> methods, List<String> restrictions) {}

    private final JavacTask task;
    private final CompiledTypes compiled;
    private final BufferedWriter writer;
    private final Map<CompilationUnitTree, FlowSource> sources = new IdentityHashMap<>();

    HttpRouteWriter(JavacTask task, CompiledTypes compiled, BufferedWriter writer) {
        this.task = task;
        this.compiled = compiled;
        this.writer = writer;
    }

    void write(String framework, Route route) throws IOException {
        var source = source(route.source().getCompilationUnit());
        var tree = route.source().getLeaf();
        long start = source.start(tree);
        var site = FlowJson.object("file", source.file, "line", source.unit.getLineMap().getLineNumber(start),
                "column", source.unit.getLineMap().getColumnNumber(start), "span", source.span(tree));
        var fact = FlowJson.object("framework", framework, "symbol", route.symbol(), "path", route.path(),
                "methods", route.methods(), "site", site, "restrictions", route.restrictions());
        ContextTsv.write(writer, "http-route", "", "", FlowJson.encode(fact), "", "", "", "", "");
    }

    void diagnostic(String reason) throws IOException {
        ContextTsv.write(writer, "http-diagnostic", "", "", FlowJson.encode(reason), "", "", "", "", "");
    }

    private FlowSource source(CompilationUnitTree unit) throws IOException {
        if (!sources.containsKey(unit)) sources.put(unit, new FlowSource(unit, task, compiled));
        return sources.get(unit);
    }
}
