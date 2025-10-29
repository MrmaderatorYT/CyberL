package com.cyberl;

public class Token {
    public enum TokenKind {
        EOF,
        IDENT,
        NUMBER,
        KW_FN,
        KW_LET,
        KW_RETURN,
        KW_END,
        KW_INT,
        KW_PRINT,
        LPAREN,
        RPAREN,
        COMMA,
        SEMI,
        EQ,
        PLUS,
        MINUS,
        MUL,
        DIV
    }

    private final TokenKind kind;
    private final String lexeme;
    private final long numberValue;
    private final int line;
    private final int col;

    public Token(TokenKind kind, int line, int col) {
        this(kind, "", 0, line, col);
    }

    public Token(TokenKind kind, String lexeme, int line, int col) {
        this(kind, lexeme, 0, line, col);
    }

    public Token(TokenKind kind, long numberValue, int line, int col) {
        this(kind, "", numberValue, line, col);
    }

    private Token(TokenKind kind, String lexeme, long numberValue, int line, int col) {
        this.kind = kind;
        this.lexeme = lexeme;
        this.numberValue = numberValue;
        this.line = line;
        this.col = col;
    }

    public TokenKind getKind() {
        return kind;
    }

    public String getLexeme() {
        return lexeme;
    }

    public long getNumberValue() {
        return numberValue;
    }

    public int getLine() {
        return line;
    }

    public int getCol() {
        return col;
    }

    @Override
    public String toString() {
        switch (kind) {
            case IDENT: return "Ident(" + lexeme + ") at " + line + ":" + col;
            case NUMBER: return "Number(" + numberValue + ") at " + line + ":" + col;
            case EOF: return "EOF";
            default: return kind.toString();
        }
    }
}

