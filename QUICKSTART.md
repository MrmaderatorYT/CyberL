# Швидкий старт з CyberL

## Вибір реалізації

### Використовуйте Rust, якщо:
- ✅ Вам потрібна максимальна продуктивність
- ✅ Ви знайомі з системним програмуванням
- ✅ Вам не потрібні зовнішні залежності у виконуваному файлі

### Використовуйте Java, якщо:
- ✅ Ви тільки вчитеся компіляторам
- ✅ Вам зручніше працювати з ООП
- ✅ У вас є JVM і ви хочете швидко почати

---

## Швидкий старт: Rust

```bash
# 1. Перейдіть до кореня проєкту
cd /path/to/CyberL

# 2. Запустіть компілятор
cargo run -- min.ml

# 3. Зкомпілюйте та запустіть
gcc out.c -o program && ./program
```

**Результат:**
```
5
2
```

---

## Швидкий старт: Java

```bash
# 1. Перейдіть до Java реалізації
cd /path/to/CyberL/java-impl

# 2. Зберіть проєкт (потрібно зробити один раз)
mvn clean package

# 3. Використайте скрипт компіляції
./compile.sh examples/arithmetic.cyberl
```

**Результат:**
```
=== Компіляція CyberL -> C ===
Generated out.c — compile with: gcc out.c -o program && ./program

=== Компіляція C -> виконуваний файл ===

=== Запуск програми ===
30
13

=== Завершено ===
```

---

## Створення власної програми

### 1. Створіть файл `hello.cyberl`:

```cyberl
fn main() int =
    print(42);
    return 0;
end
```

### 2. Скомпілюйте (Rust):

```bash
cargo run -- hello.cyberl
gcc out.c -o program && ./program
```

### 2. Або скомпілюйте (Java):

```bash
cd java-impl
./compile.sh hello.cyberl
```

---

## Приклади програм

### Проста функція

```cyberl
fn square(x int) int =
    return x * x;
end

fn main() int =
    let result int = square(5);
    print(result);  // 25
    return 0;
end
```

### Декілька обчислень

```cyberl
fn calculate(a int, b int) int =
    let sum int = a + b;
    let product int = a * b;
    return product - sum;
end

fn main() int =
    let x int = calculate(10, 5);
    print(x);  // 50 - 15 = 35
    return 0;
end
```

### Складні вирази

```cyberl
fn main() int =
    // Враховуються пріоритети операцій
    let result int = 2 + 3 * 4;  // = 14, не 20
    print(result);
    
    let another int = (2 + 3) * 4;  // = 20
    print(another);
    
    return 0;
end
```

---

## Тестування обох реалізацій

Щоб переконатися, що обидві реалізації працюють однаково:

```bash
# З кореня проєкту
cd /path/to/CyberL

# Rust версія
cargo run -- min.ml
cp out.c out_rust.c

# Java версія
java -jar java-impl/target/cyberl-compiler-1.0.0-jar-with-dependencies.jar min.ml
cp out.c out_java.c

# Порівняння
diff out_rust.c out_java.c
# Якщо немає виводу — файли ідентичні! ✅
```

---

## Поширені помилки

### 1. Відсутність функції main

❌ **Помилка:**
```
Error: main function not found
```

✅ **Рішення:** Додайте функцію `main`:
```cyberl
fn main() int =
    return 0;
end
```

### 2. Невідповідність типів

❌ **Помилка:**
```
Error: Cannot assign int to x:string
```

✅ **Рішення:** CyberL підтримує тільки тип `int`. Використовуйте:
```cyberl
let x int = 42;
```

### 3. Забули крапку з комою

❌ **Помилка:**
```
Error: Expected ';', got ...
```

✅ **Рішення:** Додайте `;` після кожного виразу:
```cyberl
let x int = 10;
print(x);
return 0;
```

---

## Наступні кроки

1. 📖 Прочитайте [README.md](README.md) для повного огляду
2. 🔍 Дивіться [java-impl/COMPARISON.md](java-impl/COMPARISON.md) для порівняння реалізацій
3. 💡 Вивчайте приклади у `java-impl/examples/`
4. 🛠 Експериментуйте з власними програмами!

---

## Корисні команди

### Rust
```bash
cargo build --release    # Оптимізована збірка
cargo test              # Запуск тестів
cargo clean             # Очищення build артефактів
```

### Java
```bash
mvn clean               # Очищення
mvn compile             # Тільки компіляція
mvn package             # Повна збірка з JAR
mvn exec:java -Dexec.mainClass="com.cyberl.Main" -Dexec.args="input.ml"  # Запуск без JAR
```

---

## Отримання допомоги

- 📧 Повідомте про проблему у Issues
- 📚 Читайте документацію у `README.md`
- 🔬 Вивчайте вихідний код у `src/` (Rust) або `java-impl/src/` (Java)

Успіхів у вивченні компіляторів! 🚀

