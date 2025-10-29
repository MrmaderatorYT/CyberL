#include <stdio.h>

int add(int a, int b);
int main();

int add(int a, int b) {
    return (a + b);
}

int main() {
    int x = add(1, 1);
    int y = add(x, 3);
    printf("%d\n", y);
    printf("%d\n", x);
    return 0;
}

