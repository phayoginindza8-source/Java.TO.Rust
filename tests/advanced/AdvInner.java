public class AdvInner { class Inner { int v = 1; } public static void main(String[] a) { System.out.println(new AdvInner().new Inner().v); } }
