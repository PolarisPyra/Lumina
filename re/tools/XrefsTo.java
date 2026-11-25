// List the functions that reference each given address, with the kind of each reference.
// Usage (headless): -postScript XrefsTo.java <out-file> <hex-address1> <hex-address2> ...
// Writes one "<address> <ref-type> <from> <function>" line per reference.

import java.io.PrintWriter;

import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;

public class XrefsTo extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        try (PrintWriter out = new PrintWriter(args[0], "UTF-8")) {
            for (int i = 1; i < args.length; i++) {
                Address target = toAddr(args[i]);
                for (Reference ref : getReferencesTo(target)) {
                    Function f = getFunctionContaining(ref.getFromAddress());
                    String name = f == null ? "-" : f.getName() + " " + f.getEntryPoint();
                    out.println(args[i] + " " + ref.getReferenceType() + " " + ref.getFromAddress() + " " + name);
                }
            }
        }
    }
}
