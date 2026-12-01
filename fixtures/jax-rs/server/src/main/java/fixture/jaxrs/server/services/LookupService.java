package fixture.jaxrs.server.services;

import fixture.jaxrs.server.persistence.LookupRepository;

public final class LookupService {
    public static String read(String key) {
        return LookupRepository.find(key);
    }
}
