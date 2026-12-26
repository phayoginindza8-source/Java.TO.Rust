// Unbounded allocation loop - known limitation under model B object cycles
// This case is designed to exercise the object cycle leak documented in AC-V1-14.
// It is not expected to translate without diagnostics; the leak is a known limitation.
public class UnboundedLoop { 
    Object ref;
    void cycle() { ref = new UnboundedLoop(); ref.ref = this; } 
    void go() { while(true) { cycle(); } }
}