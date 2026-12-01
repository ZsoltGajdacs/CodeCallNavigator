package fixture.jaxrs.server;

import fixture.jaxrs.api.UnrelatedContracts.PathOnly;
import fixture.jaxrs.api.UnrelatedContracts.VerbOnly;

public final class UnrelatedHandler implements PathOnly, VerbOnly {
    @Override
    public String lookup() {
        return "unrelated";
    }
}
