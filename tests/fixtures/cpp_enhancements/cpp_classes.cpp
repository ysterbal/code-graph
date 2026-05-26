// Test C++ class with methods

class Calculator {
private:
    double result;

public:
    // Constructor
    Calculator() : result(0) {}
    
    // Destructor
    ~Calculator() {}
    
    // Methods
    void add(double value) {
        result += value;
    }
    
    void subtract(double value) {
        result -= value;
    }
    
    double getResult() const {
        return result;
    }
    
    void reset() {
        result = 0;
    }
};

// Class with private methods
class PrivateMethods {
private:
    int helper(int x) {
        return x * 2;
    }
    
public:
    int publicMethod(int input) {
        return helper(input);
    }
};

// Inheritance example
class Base {
public:
    virtual void baseMethod() {}
    virtual ~Base() {}
};

class Derived : public Base {
public:
    void derivedMethod() override {}
    void baseMethod() override {}  // Override base method
};
