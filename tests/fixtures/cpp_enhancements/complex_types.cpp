// Test C++ with complex types

// Function with pointer parameters
void processData(int* data, size_t count) {
    for (size_t i = 0; i < count; i++) {
        data[i] *= 2;
    }
}

// Function with reference parameters
void swapValues(int& a, int& b) {
    int temp = a;
    a = b;
    b = temp;
}

// Function returning pointer
int* createArray(size_t size) {
    return new int[size];
}

// Function returning reference
int& getValue(int* arr, size_t index) {
    return arr[index];
}

// Pointer to function
void registerCallback(void (*callback)(int)) {
    // Register callback...
}

// Class with pointer members
class Buffer {
private:
    char* data;
    size_t capacity;

public:
    Buffer(size_t cap) : capacity(cap) {
        data = new char[capacity];
    }
    
    ~Buffer() {
        delete[] data;
    }
    
    void write(const char* src, size_t len) {
        // Write to buffer...
    }
    
    char* getData() {
        return data;
    }
};

// Class with reference members (via pointer wrapper)
class Config {
private:
    std::string& configPath;

public:
    Config(std::string& path) : configPath(path) {}
    
    std::string& getPath() {
        return configPath;
    }
};

// Template function
template<typename T>
T max(T a, T b) {
    return (a > b) ? a : b;
}

// Template class
template<typename T, typename U>
class Pair {
private:
    T first;
    U second;

public:
    Pair(T f, U s) : first(f), second(s) {}
    
    T getFirst() const { return first; }
    U getSecond() const { return second; }
};
