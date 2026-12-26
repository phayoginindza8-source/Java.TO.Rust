class Base {
    static int baseStatic = mark("base-static-field");
    int baseInst = mark("base-inst-field");
    Base() { mark("base-ctor"); }
    static int mark(String s) { System.out.println(s); return 1; }
}

class Derived extends Base {
    static int derStatic = mark("derived-static-field");
    int derInst = mark("derived-inst-field");
    {
        mark("derived-inst-block");
    }
    Derived() {
        mark("derived-ctor");
    }
    static int mark(String s) { System.out.println(s); return 2; }
}

public class InitOrder {
    public static void main(String[] args) {
        Derived d = new Derived();
        System.out.println(d.baseInst + d.derInst);
    }
}
