#include <stdio.h>

int max(int a, int b);
int is_positive(int x);
int abs(int x);
int main();

int max(int a, int b) {
    if ((a > b)) {
        return a;
    } else {
        return b;
    }
}

int is_positive(int x) {
    return (x > 0);
}

int abs(int x) {
    if ((x < 0)) {
        return (0 - x);
    } else {
        return x;
    }
}

int main() {
    int x = 10;
    int y = 20;
    int maximum = max(x, y);
    printf("%d\n", maximum);
    int is_pos = is_positive(x);
    if (is_pos) {
        printf("%d\n", 1);
    } else {
        printf("%d\n", 0);
    }
    int neg = (0 - 15);
    int absolute = abs(neg);
    printf("%d\n", absolute);
    int equal = (x == 10);
    if (equal) {
        printf("%d\n", 100);
    }
    int not_equal = (x != y);
    if (not_equal) {
        printf("%d\n", 200);
    }
    return 0;
}

