class Box { int v; Box(int v) { this.v = v; } }
class Probe {
    boolean eq(Object o) { Box b = (Box) o; return b.v == 7; }
    public static void main(String[] a) { System.out.println(new Probe().eq(new Box(7))); }
}
