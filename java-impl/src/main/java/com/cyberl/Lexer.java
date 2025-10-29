package com.cyberl;

public class Lexer {
    private final String src;
    private final char[] chars;
    private int pos;
    private int line;
    private int col;
    private Token current;

    public Lexer(String src) throws ParseException {
        this.src = src;
        this.chars = src.toCharArray();
        this.pos = 0;
        this.line = 1;
        this.col = 1;
        this.current = nextToken();
    }

    public Token getCurrent() {
        return current;
    }

    private Character peek() {
        if (pos >= chars.length) return null;
        return chars[pos];
    }

    private Character bump() {
        Character c = peek();
        if (c != null) {
            if (c == '\n') {
                line++;
                col = 1;
            } else {
                col++;
            }
            pos++;
        }
        return c;
    }

    private void skipWhitespaceAndComments() {
        while (true) {
            Character c = peek();
            if (c == null) break;
            
            if (Character.isWhitespace(c)) {
                bump();
            } else if (c == '/' && pos + 1 < chars.length && chars[pos + 1] == '/') {
                // Skip line comment
                while (peek() != null && peek() != '\n') {
                    bump();
                }
            } else {
                break;
            }
        }
    }

    public Token nextToken() throws ParseException {
        skipWhitespaceAndComments();
        int tokenLine = line;
        int tokenCol = col;

        Character ch = peek();
        if (ch == null) {
            return new Token(Token.TokenKind.EOF, tokenLine, tokenCol);
        }

        // Identifiers and keywords
        if (Character.isLetter(ch) || ch == '_') {
            StringBuilder sb = new StringBuilder();
            while (peek() != null && (Character.isLetterOrDigit(peek()) || peek() == '_')) {
                sb.append(bump());
            }
            String word = sb.toString();
            Token.TokenKind kind;
            switch (word) {
                case "fn": kind = Token.TokenKind.KW_FN; break;
                case "let": kind = Token.TokenKind.KW_LET; break;
                case "return": kind = Token.TokenKind.KW_RETURN; break;
                case "end": kind = Token.TokenKind.KW_END; break;
                case "int": kind = Token.TokenKind.KW_INT; break;
                case "print": kind = Token.TokenKind.KW_PRINT; break;
                default: kind = Token.TokenKind.IDENT;
            }
            return kind == Token.TokenKind.IDENT 
                ? new Token(kind, word, tokenLine, tokenCol)
                : new Token(kind, tokenLine, tokenCol);
        }

        // Numbers
        if (Character.isDigit(ch)) {
            StringBuilder sb = new StringBuilder();
            while (peek() != null && Character.isDigit(peek())) {
                sb.append(bump());
            }
            long value = Long.parseLong(sb.toString());
            return new Token(Token.TokenKind.NUMBER, value, tokenLine, tokenCol);
        }

        // Single-char tokens
        bump();
        Token.TokenKind kind;
        switch (ch) {
            case '(': kind = Token.TokenKind.LPAREN; break;
            case ')': kind = Token.TokenKind.RPAREN; break;
            case ',': kind = Token.TokenKind.COMMA; break;
            case ';': kind = Token.TokenKind.SEMI; break;
            case '=': kind = Token.TokenKind.EQ; break;
            case '+': kind = Token.TokenKind.PLUS; break;
            case '-': kind = Token.TokenKind.MINUS; break;
            case '*': kind = Token.TokenKind.MUL; break;
            case '/': kind = Token.TokenKind.DIV; break;
            default:
                throw new ParseException("Unknown character: '" + ch + "'");
        }
        return new Token(kind, tokenLine, tokenCol);
    }

    public void bumpToken() throws ParseException {
        current = nextToken();
    }
}

