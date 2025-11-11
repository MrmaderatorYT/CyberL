# 🎉 CyberL 1.1.0 - Великий реліз!

## Що нового?

Версія 1.1.0 додає **булевий тип**, **оператори порівняння** та **умовні оператори if-else**!

### ✨ Основні можливості

#### Булевий тип
```cyberl
let is_valid bool = true;
let is_negative bool = false;

fn is_positive(x int) bool =
    return x > 0;
end
```

#### Оператори порівняння
```cyberl
let equal bool = x == y;       // Рівність
let not_equal bool = x != y;   // Нерівність
let less bool = x < y;         // Менше
let less_eq bool = x <= y;     // Менше або дорівнює
let greater bool = x > y;      // Більше
let greater_eq bool = x >= y;  // Більше або дорівнює
```

#### If-Else
```cyberl
if x > 0 then
    print(1);
else
    print(0);
end
```

### 📝 Повний приклад

```cyberl
fn max(a int, b int) int =
    if a > b then
        return a;
    else
        return b;
    end
end

fn is_even(n int) bool =
    let remainder int = n - (n / 2) * 2;
    return remainder == 0;
end

fn abs(x int) int =
    if x < 0 then
        return 0 - x;
    else
        return x;
    end
end

fn main() int =
    let x int = 10;
    let y int = -5;
    
    let maximum int = max(x, y);
    print(maximum);  // 10
    
    let absolute int = abs(y);
    print(absolute);  // 5
    
    if is_even(x) then
        print(100);  // 100
    end
    
    return 0;
end
```

### 🚀 Як використовувати

1. **Оновіть репозиторій:**
```bash
git pull origin main
```

2. **Зберіть проект:**
```bash
cargo build --release
```

3. **Спробуйте новий приклад:**
```bash
cargo run -- test_new.cyberl
gcc out.c -o program && ./program
```

### 📖 Документація

- **Веб-документація:** Відкрийте `docs/index.html`
- **Changelog:** Дивіться `CHANGELOG_RUST.md`
- **Приклади:** Файл `test_new.cyberl`

### 🔧 Технічні деталі

**Що змінилося:**
- `Expr::Bool(bool)` - новий вид виразів
- `Stmt::If` - новий вид операторів
- `Expr::BinOp` тепер використовує `String` для операторів
- Покращена система пріоритетів: порівняння (5-7) < арифметика (10-20)
- Bool в C представлений як `int` (0 або 1)

**Сумісність:**
- ✅ Зворотньо сумісно з версією 0.9.0
- ✅ Всі старі програми працюватимуть без змін
- ✅ Нові можливості опціональні

### 📊 Статистика

- **Нові токени:** 9 (KwBool, KwTrue, KwFalse, KwIf, KwElse, KwThen, EqEq, NotEq, Lt, Le, Gt, Ge)
- **Нові типи AST:** 2 (Expr::Bool, Stmt::If)
- **Рядків коду додано:** ~150
- **Час компіляції:** без змін (~2 сек)

### 🎯 Що далі?

**Версія 1.2.0 (наступна):**
- Логічні оператори (`&&`, `||`, `!`)
- Унарні оператори (`-`, `!`)
- Покращені повідомлення про помилки

**Версія 1.3.0:**
- Цикл `while`
- Масиви

### 🐛 Відомі обмеження

- Немає логічних операторів (`&&`, `||`, `!`)
- Немає унарного мінуса
- Немає циклів
- `print()` працює тільки з `int`

### 💬 Зворотній зв'язок

Знайшли баг або маєте ідею? Створіть Issue на GitHub!

---

**Дата релізу:** 11 листопада 2025  
**Версія:** 1.1.0  
**Ліцензія:** MIT

