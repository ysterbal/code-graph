// Test various C function patterns

// Simple function
int add(int a, int b) {
    return a + b;
}

// Function with pointer return type
char* get_string(void) {
    static char buffer[100];
    return buffer;
}

// Function with pointer parameter
void process_data(int* data, size_t count) {
    for (size_t i = 0; i < count; i++) {
        data[i] *= 2;
    }
}

// Function with multiple parameters
double calculate_area(double radius, double height) {
    return 3.14159 * radius * radius * height;
}

// Static function
static int helper_function(int x) {
    return x * 2;
}

// Function returning struct pointer
typedef struct {
    int x;
    int y;
} Point;

Point* create_point(int x, int y) {
    static Point p = {x, y};
    return &p;
}

// Main function
int main(int argc, char** argv) {
    int result = add(5, 3);
    char* str = get_string();
    return 0;
}
