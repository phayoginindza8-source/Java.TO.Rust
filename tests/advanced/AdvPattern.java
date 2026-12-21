public class AdvPattern { public static void main(String[] a) { Object o = "x"; int r = switch (o) { case String s -> s.length(); default -> 0; }; System.out.println(r); } }
