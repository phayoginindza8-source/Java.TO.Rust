class Box {
    int v;
    Box(int v) { this.v = v; }
    public boolean equals(Object o) { return o instanceof Box && ((Box) o).v == v; }
    public int hashCode() { return v * 31; }
}

public class Identity {
    public static void main(String[] args) {
        Box a = new Box(7);
        Box b = new Box(7);
        Box c = a;
        System.out.println(a == b);       // false (identity)
        System.out.println(a == c);       // true (aliasing)
        System.out.println(a.equals(b));  // true (value)
        System.out.println(a.hashCode() == b.hashCode()); // true
        c.v = 9;
        System.out.println(a.v);          // 9 (aliasing visible)
        System.out.println(a.equals(b));  // false now
    }
}
