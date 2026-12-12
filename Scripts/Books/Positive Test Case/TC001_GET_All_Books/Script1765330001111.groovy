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

'Kirim request GET /api/v1/Books'
ResponseObject response = WS.sendRequest(findTestObject('Books/GET_All_Books'))

'Validasi status code'
WS.verifyResponseStatusCode(response, 200)

'Validasi data: list buku tidak kosong'
def books = new JsonSlurper().parseText(response.getResponseText())
KeywordUtil.logInfo('Jumlah buku: ' + books.size())
WS.verifyGreaterThan(books.size(), 0)

'Validasi struktur data: semua field wajib ada di item pertama'
def firstBook = books[0]
for (String field : expectedFields.split(',')) {
    WS.verifyEqual(firstBook.containsKey(field.trim()), true)
}
WS.verifyElementPropertyValue(response, '[0].id', 1)
WS.verifyElementPropertyValue(response, '[0].title', 'Book 1')

KeywordUtil.logInfo('Environment: ' + GlobalVariable.environment + ' | baseUrl: ' + GlobalVariable.baseUrl)
'Validasi response time'
long responseTime = response.getElapsedTime()
KeywordUtil.logInfo('Response time: ' + responseTime + ' ms')
if (responseTime <= GlobalVariable.maxResponseTime) {
    KeywordUtil.logInfo('Response time masih di bawah batas ' + GlobalVariable.maxResponseTime + ' ms')
} else {
    KeywordUtil.markWarning('Response time ' + responseTime + ' ms melebihi batas ' + GlobalVariable.maxResponseTime + ' ms')
}
