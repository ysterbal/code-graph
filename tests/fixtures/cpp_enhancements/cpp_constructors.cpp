// Test C++ constructors and destructors

class Person {
private:
    std::string name;
    int age;

public:
    // Default constructor
    Person() : name(""), age(0) {}
    
    // Parameterized constructor
    Person(std::string n, int a) : name(n), age(a) {}
    
    // Copy constructor
    Person(const Person& other) : name(other.name), age(other.age) {}
    
    // Destructor
    ~Person() {}
    
    // Getter methods
    std::string getName() const { return name; }
    int getAge() const { return age; }
};

class Resource {
private:
    int* data;

public:
    // Constructor with allocation
    Resource() {
        data = new int[100];
    }
    
    // Destructor with cleanup
    ~Resource() {
        delete[] data;
    }
    
    // Move constructor (C++11)
    Resource(Resource&& other) noexcept : data(other.data) {
        other.data = nullptr;
    }
    
    // Copy assignment
    Resource& operator=(const Resource& other) {
        if (this != &other) {
            delete[] data;
            data = new int[100];
            // copy data...
        }
        return *this;
    }
};

// Template class with constructor
template<typename T>
class Container {
private:
    T* items;
    size_t count;

public:
    Container() : items(nullptr), count(0) {}
    
    ~Container() {
        delete[] items;
    }
    
    void add(const T& item) {
        // Implementation...
    }
};
