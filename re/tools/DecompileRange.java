// Decompile every function whose entry point lies in [start, end).
// Usage (headless): -postScript DecompileRange.java <out-file> <start> <end>
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.AddressSet;
import ghidra.program.model.listing.Function;

import java.io.PrintWriter;

public class DecompileRange extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        AddressSet range = new AddressSet(toAddr(args[1]), toAddr(args[2]).subtract(1));
        try (PrintWriter out = new PrintWriter(args[0], "UTF-8")) {
            for (Function f : currentProgram.getFunctionManager().getFunctions(range, true)) {
                DecompileResults res = decomp.decompileFunction(f, 180, monitor);
                out.println("=== " + f.getName() + " " + f.getEntryPoint());
                out.println(res.getDecompiledFunction() == null ? "<fail>" : res.getDecompiledFunction().getC());
            }
        }
    }
}
