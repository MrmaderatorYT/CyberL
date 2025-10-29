# CyberL Compiler - Java Implementation

Реалізація компілятора мови програмування CyberL на Java.

## Опис

Це Java-версія компілятора CyberL, що виконує ті самі функції, що й Rust-версія:
- Лексичний аналіз (Lexer)
- Синтаксичний аналіз (Parser)
- Перевірка типів (TypeChecker)
- Генерація C коду (CodeGenerator)

## Вимоги

- Java 11 або новіша версія
- Maven 3.6+ (для збірки)
- GCC (для компіляції згенерованого C коду)

## Встановлення та запуск

### Збірка проєкту

```bash
cd java-impl
mvn clean package
```

Це створить два JAR файли в директорії `target/`:
- `cyberl-compiler-1.0.0.jar` - базовий JAR
- `cyberl-compiler-1.0.0-jar-with-dependencies.jar` - JAR з усіма залежностями

### Використання

1. Компіляція вихідного файлу:
```bash
java -jar target/cyberl-compiler-1.0.0-jar-with-dependencies.jar ../min.ml
```

2. Це згенерує файл `out.c`. Щоб зібрати та запустити:
```bash
gcc out.c -o program && ./program
```

### Альтернативний спосіб запуску (без збірки JAR)

```bash
# Компіляція
mvn compile

# Запуск
mvn exec:java -Dexec.mainClass="com.cyberl.Main" -Dexec.args="../min.ml"
```

## Структура проєкту

```
java-impl/
├── pom.xml                          # Maven конфігурація
├── README.md                        # Ця документація
└── src/
    └── main/
        └── java/
            └── com/
                └── cyberl/
                    ├── AST.java              # Абстрактне синтаксичне дерево
                    ├── CodeGenerator.java    # Генератор C коду
                    ├── Lexer.java            # Лексичний аналізатор
                    ├── Main.java             # Головний клас
                    ├── Parser.java           # Синтаксичний аналізатор
                    ├── ParseException.java   # Виключення
                    ├── Token.java            # Токени
                    └── TypeChecker.java      # Перевірка типів
```

## Приклад коду (min.ml)

```
fn add(a int, b int) int =
    return a + b;
end

fn main() int =
    let x int = add(1, 1);
    let y int = add(x, 3);
    print(y);
    print(x);
    return 0;
end
```

## Особливості мови

- Функції з параметрами та поверненням значення
- Тип даних: `int`
- Локальні змінні (`let`)
- Бінарні операції: `+`, `-`, `*`, `/`
- Вбудована функція `print()` для виводу
- Коментарі: `// коментар до кінця рядка`

## Відмінності від Rust версії

Java-версія функціонально ідентична Rust-версії, але використовує:
- Visitor Pattern для обходу AST
- Maven для управління проєктом
- Стандартну бібліотеку Java для I/O операцій

## Розробка

Для додавання нових можливостей:
1. Додайте нові токени в `Token.java`
2. Розширте граматику в `Parser.java`
3. Додайте перевірки типів в `TypeChecker.java`
4. Оновіть генератор коду в `CodeGenerator.java`

## Ліцензія

MIT License

