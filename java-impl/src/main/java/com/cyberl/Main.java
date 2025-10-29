package com.cyberl;

import java.nio.file.Files;
import java.nio.file.Paths;

public class Main {
    public static void main(String[] args) {
        if (args.length < 1) {
            System.err.println("Usage: java -jar cyberl.jar <input.mylang>");
            System.exit(1);
        }

        String inputPath = args[0];

        try {
            // Read source file
            String source = new String(Files.readAllBytes(Paths.get(inputPath)));

            // Lexer
            Lexer lexer = new Lexer(source);

            // Parser
            Parser parser = new Parser(lexer);
            AST.Program program = parser.parseProgram();

            // Type checking
            TypeChecker.typeCheckProgram(program);

            // Code generation
            CodeGenerator.generateCode(program, "out.c");

            System.out.println("Generated out.c — compile with: gcc out.c -o program && ./program");

        } catch (ParseException e) {
            System.err.println("Error: " + e.getMessage());
            System.exit(1);
        } catch (Exception e) {
            System.err.println("Unexpected error: " + e.getMessage());
            e.printStackTrace();
            System.exit(1);
        }
    }
}

