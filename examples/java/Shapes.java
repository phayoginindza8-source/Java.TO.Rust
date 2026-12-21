class Shape {
    int area() { return 0; }
}

class Square extends Shape {
    int side;
    Square(int s) { side = s; }
    int area() { return side * side; }
}

public class Shapes {
    public static void main(String[] args) {
        Shape s = new Square(9);
        System.out.println(s.area());
    }
}
