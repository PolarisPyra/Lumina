// Decompile every function that references one of the given strings (ASCII or UTF-16).
// Usage (headless): -postScript DecompileByString.java <out-file> <needle1> <needle2> ...
// Writes "=== <needle> @ <func>" sections followed by C pseudo-code.
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;

import java.io.PrintWriter;
import java.util.LinkedHashSet;
import java.util.Set;

public class DecompileByString extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        Set<Function> done = new LinkedHashSet<>();
        try (PrintWriter out = new PrintWriter(args[0], "UTF-8")) {
            for (int i = 1; i < args.length; i++) {
                String needle = args[i];
                DataIterator it = currentProgram.getListing().getDefinedData(true);
                while (it.hasNext()) {
                    Data d = it.next();
                    Object v = d.getValue();
                    if (!(v instanceof String) || !needle.equals(v)) {
                        continue;
                    }
                    for (Reference r : getReferencesTo(d.getAddress())) {
                        Function f = getFunctionContaining(r.getFromAddress());
                        if (f == null || !done.add(f)) {
                            continue;
                        }
                        DecompileResults res = decomp.decompileFunction(f, 120, monitor);
                        out.println("=== " + needle + " @ " + f.getName() + " " + f.getEntryPoint());
                        out.println(res.getDecompiledFunction() == null ? "<fail>" : res.getDecompiledFunction().getC());
                    }
                }
            }
        }
    }
}
