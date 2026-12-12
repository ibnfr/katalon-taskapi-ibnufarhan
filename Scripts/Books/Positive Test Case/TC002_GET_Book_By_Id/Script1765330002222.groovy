import static com.kms.katalon.core.checkpoint.CheckpointFactory.findCheckpoint
import static com.kms.katalon.core.testcase.TestCaseFactory.findTestCase
import static com.kms.katalon.core.testdata.TestDataFactory.findTestData
import static com.kms.katalon.core.testobject.ObjectRepository.findTestObject
import com.kms.katalon.core.checkpoint.Checkpoint as Checkpoint
import com.kms.katalon.core.configuration.RunConfiguration as RunConfiguration
import com.kms.katalon.core.mobile.keyword.MobileBuiltInKeywords as Mobile
import com.kms.katalon.core.model.FailureHandling as FailureHandling
import com.kms.katalon.core.testcase.TestCase as TestCase
import com.kms.katalon.core.testdata.TestData as TestData
import com.kms.katalon.core.testobject.ResponseObject as ResponseObject
import com.kms.katalon.core.testobject.TestObject as TestObject
import com.kms.katalon.core.util.KeywordUtil as KeywordUtil
import com.kms.katalon.core.util.internal.PathUtil as PathUtil
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webui.keyword.WebUiBuiltInKeywords as WebUI
import groovy.json.JsonSlurper as JsonSlurper
import internal.GlobalVariable as GlobalVariable

KeywordUtil.logInfo('Data: id=' + id + ' | expectedTitle=' + expectedTitle + ' | expectedPageCount=' + expectedPageCount)

'Kirim request GET /api/v1/Books/{id} dengan id dari variabel'
ResponseObject response = WS.sendRequest(findTestObject('Books/GET_Book_By_Id', [('id') : id]))

WS.verifyResponseStatusCode(response, 200)
WS.verifyElementPropertyValue(response, 'id', Integer.parseInt(id.toString()))
WS.verifyElementPropertyValue(response, 'title', expectedTitle)
WS.verifyElementPropertyValue(response, 'pageCount', Integer.parseInt(expectedPageCount.toString()))

'Validasi tipe data'
def book = new JsonSlurper().parseText(response.getResponseText())
WS.verifyEqual(book.id instanceof Integer, true)
WS.verifyEqual(book.title instanceof String, true)
WS.verifyEqual(book.pageCount instanceof Integer, true)

KeywordUtil.logInfo('Environment: ' + GlobalVariable.environment + ' | baseUrl: ' + GlobalVariable.baseUrl)
'Validasi response time'
long responseTime = response.getElapsedTime()
KeywordUtil.logInfo('Response time: ' + responseTime + ' ms')
if (responseTime <= GlobalVariable.maxResponseTime) {
    KeywordUtil.logInfo('Response time masih di bawah batas ' + GlobalVariable.maxResponseTime + ' ms')
} else {
    KeywordUtil.markWarning('Response time ' + responseTime + ' ms melebihi batas ' + GlobalVariable.maxResponseTime + ' ms')
}
