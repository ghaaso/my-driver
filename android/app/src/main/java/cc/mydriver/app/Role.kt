package cc.mydriver.app

/** The two roles of the one app (PROF-007): chosen once, on the first screen; the other role is then unreachable. */
enum class Role(val id: String) {
    OWNER("owner"),
    DRIVER("driver");

    companion object {
        fun of(id: String?): Role? = entries.firstOrNull { it.id == id }
    }
}

/** A tiny persistent string store (SharedPreferences in the app, a map in the tests). */
interface KeyValue {
    fun get(key: String): String?

    /** Writes and returns only when the value is stored. */
    fun put(key: String, value: String)
}

class RoleLockedException(val chosen: Role?, val asked: Role) :
    IllegalStateException(if (chosen == null) "no role is chosen yet" else "this install is the ${chosen.id} app; the ${asked.id} screens are not reachable")

/**
 * Remembers the role. Once a role is chosen, choosing the other one is refused and the other role's entries are unreachable;
 * there is no way back except removing the app's data.
 */
class RoleStore(private val store: KeyValue) {
    val chosen: Role? get() = Role.of(store.get(KEY))

    /** Chooses [role]; false (and nothing changes) when the other role was chosen before. */
    fun choose(role: Role): Boolean {
        val current = chosen
        if (current != null) return current == role
        store.put(KEY, role.id)
        return true
    }

    /** Whether the screens of [role] may be opened in this install. */
    fun canEnter(role: Role): Boolean = chosen == role

    /** Throws [RoleLockedException] unless [role] is the chosen one. */
    fun require(role: Role): Role {
        val current = chosen
        if (current != role) throw RoleLockedException(current, role)
        return role
    }

    private companion object {
        const val KEY = "role"
    }
}
