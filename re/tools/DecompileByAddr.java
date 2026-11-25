// Decompile the functions containing the given addresses (duplicates skipped).
// Usage (headless): -postScript DecompileByAddr.java <out-file> <addr1> <addr2> ...
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;

import java.io.PrintWriter;

public class DecompileByAddr extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        try (PrintWriter out = new PrintWriter(args[0], "UTF-8")) {
            for (int i = 1; i < args.length; i++) {
                Function f = getFunctionContaining(toAddr(args[i]));
                if (f == null) {
                    out.println("=== " + args[i] + " <no function>");
                    continue;
                }
                DecompileResults res = decomp.decompileFunction(f, 180, monitor);
                out.println("=== " + f.getName() + " " + f.getEntryPoint());
                out.println(res.getDecompiledFunction() == null ? "<fail>" : res.getDecompiledFunction().getC());
            }
        }
    }
}
