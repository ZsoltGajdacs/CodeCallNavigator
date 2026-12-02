"""Check the fail-closed Java declaration grammar with in-memory source text."""

from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from verification.java_declarations import java_declarations_only


class JavaDeclarationPolicyTests(unittest.TestCase):
    def test_annotated_and_nested_interfaces_have_no_executable_bodies(self):
        declarations = """
            package sample;
            import javax.ws.rs.Path;

            /* Text such as { execute(); } inside a comment is irrelevant. */
            @Path("/items/{id}")
            public interface Resource {
                @HttpMethod("M-SEARCH")
                @Retention(RetentionPolicy.RUNTIME)
                @interface Search {}

                @Search
                String find(@PathParam("id") String id);

                interface Nested { String get(); }
            }
        """
        self.assertTrue(java_declarations_only(declarations))

    def test_java_records_field_classes_and_generic_mapper_interfaces_are_declarations(self):
        declarations = """
            @Value @Builder public class Stock { String sku; int quantity; }
            public record Request(int quantity) {}
            @Mapper(componentModel = MappingConstants.ComponentModel.JAKARTA)
            public interface Step {
                @Mapping(target = "sku", source = "input.sku")
                Mono<Map<String, Object>> execute(Map<String, Object> input);
            }
        """
        self.assertTrue(java_declarations_only(declarations))

    def test_executable_and_unrecognized_syntax_still_requires_a_score(self):
        for source in (
            'interface Resource { default String find() { return "item"; } }',
            'interface Resource { static int find() { return 1; } }',
            'interface Resource { String VALUE = execute(); }',
            'interface Resource { interface Nested { default void run() {} } }',
            'interface Resource { @Path("/item") void find(); class Hidden {} }',
            'class Resource {}',
            'class Resource { int value = execute(); }',
            'class Resource { int value; Resource() { execute(); } }',
            'class Resource { int value; { execute(); } }',
            'record Resource(int value) { Resource { execute(); } }',
            '@Mapper(expression = runtime()) interface Resource { int find(); }',
            'package sample;',
            r'interface Resource { \u0064efault void find() {} }',
            'interface Resource { void find(); /* unfinished }',
        ):
            with self.subTest(source=source):
                self.assertFalse(java_declarations_only(source))
