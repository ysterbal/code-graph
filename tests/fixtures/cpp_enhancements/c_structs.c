// Test C struct and union definitions

// Simple struct
struct User {
    int id;
    char name[100];
};

// Struct with pointer
struct Node {
    int value;
    struct Node* next;
};

// Typedef struct
typedef struct {
    double x;
    double y;
} Vector2D;

// Nested struct
struct Outer {
    int id;
    struct Inner {
        char data[50];
    } inner;
};

// Union
union Data {
    int i;
    float f;
    char* str;
};

// Struct with function pointer
typedef struct {
    int (*callback)(int);
    void* context;
} EventHandler;

// Array of structs
struct Point points[10];
