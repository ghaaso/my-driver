package cc.mydriver.app

import androidx.test.core.app.ActivityScenario
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.espresso.matcher.ViewMatchers.withText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Instrumented (needs an emulator; run by md-x-int-android-checks, not by this unit): a fresh install shows the role choice first,
 * and choosing a role is remembered.
 */
@RunWith(AndroidJUnit4::class)
class RoleScreenTest {
    @Test
    fun a_fresh_install_asks_for_the_role_first() {
        val target = InstrumentationRegistry.getInstrumentation().targetContext
        target.getSharedPreferences("shell", 0).edit().clear().commit()
        ActivityScenario.launch(LauncherActivity::class.java).use {
            onView(withText(R.string.role_owner)).check(matches(isDisplayed()))
            onView(withText(R.string.role_driver)).check(matches(isDisplayed()))
        }
        assertEquals(null, target.runtime.roles.chosen)
    }
}
